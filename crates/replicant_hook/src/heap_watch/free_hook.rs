use core::ffi::c_void;
use core::ptr;
use std::panic;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use replicant_game::GameMemory;
use replicant_game::heap_watch::{
    CRT_FREE_FUNCTION_RVA, CRT_HEAP_HANDLE_RVA, DEFAULT_ALLOCATOR_VTABLE_RVA, FreeHit,
    GLOBAL_HEAP_ALLOCATOR_POINTER_RVAS, MAX_FREE_HITS_PER_WINDOW, WATCHED_RANGE_COUNT,
    WatchedRange, WatchedRanges, exe_rvas, freed_slot, may_overlap,
};
use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
use windows_sys::Win32::System::Memory::HeapSize;

use crate::build_gate::VerifiedBuild;
use crate::diagnostics::log_line;
use crate::game_hooks::hook_address;
use crate::memory::InProcessMemory;
use crate::net::net_clock_ms;

const NO_SKIP_ASK: u64 = u64::MAX;
const CALLER_FRAMES_CAPTURED: usize = 24;
const HEAP_SIZE_FAILED: usize = usize::MAX;

static HOOKED_BUILD: OnceLock<VerifiedBuild> = OnceLock::new();
static ORIGINAL_FREE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ARMED: AtomicBool = AtomicBool::new(false);
static RANGE_STARTS: [AtomicU64; WATCHED_RANGE_COUNT] =
    [const { AtomicU64::new(0) }; WATCHED_RANGE_COUNT];
static RANGE_LENS: [AtomicU64; WATCHED_RANGE_COUNT] =
    [const { AtomicU64::new(0) }; WATCHED_RANGE_COUNT];
static SKIP_ASK_MS: AtomicU64 = AtomicU64::new(NO_SKIP_ASK);
static HITS: Mutex<Vec<FreeHit>> = Mutex::new(Vec::new());

type CrtFree = unsafe extern "system" fn(*mut c_void);

pub(super) fn install(build: VerifiedBuild) {
    let _ = HOOKED_BUILD.set(build);
    #[expect(unsafe_code, reason = "hooks the game's CRT free by address")]
    // SAFETY: the RVA starts the game's statically linked _free_base (block), the one free every
    // game heap path reaches (aligned free FUN_14095A57C and the default allocator's free slot
    // end there), and the replacement has the same signature.
    unsafe {
        hook_address(
            "the game's CRT free (free watch)",
            (build.module_base() + CRT_FREE_FUNCTION_RVA) as usize,
            free_detour as *const () as *mut c_void,
            &ORIGINAL_FREE,
        );
    }
}

pub(super) fn log_allocator_route(build: &VerifiedBuild) {
    let memory = InProcessMemory::new(build);
    let base = build.module_base();
    for rva in GLOBAL_HEAP_ALLOCATOR_POINTER_RVAS {
        let allocator = memory
            .read_u64(base + rva)
            .ok()
            .filter(|pointer| *pointer != 0);
        let vtable = allocator.and_then(|allocator| memory.read_u64(allocator).ok());
        let default_allocator = vtable == Some(base + DEFAULT_ALLOCATOR_VTABLE_RVA);
        log_line(&format!(
            "free watch: the allocator at exe rva 0x{rva:X} is {} with vtable {}; it is the default allocator, whose free reaches the hooked CRT free: {default_allocator}",
            allocator.map_or_else(
                || String::from("not set"),
                |pointer| format!("0x{pointer:X}")
            ),
            vtable.map_or_else(
                || String::from("unreadable"),
                |vtable| format!("exe rva 0x{:X}", vtable.wrapping_sub(base))
            ),
        ));
    }
}

pub(super) fn arm(ranges: &WatchedRanges) {
    for (slot, range) in ranges.iter().enumerate() {
        RANGE_LENS[slot].store(0, Ordering::Release);
        RANGE_STARTS[slot].store(range.start, Ordering::Release);
        RANGE_LENS[slot].store(range.len, Ordering::Release);
    }
    ARMED.store(true, Ordering::Release);
}

pub(super) fn disarm() {
    ARMED.store(false, Ordering::Release);
    SKIP_ASK_MS.store(NO_SKIP_ASK, Ordering::Release);
}

pub(super) fn note_skip_ask(now_ms: u64) {
    SKIP_ASK_MS.store(now_ms, Ordering::Release);
}

pub(super) fn ms_after_skip_ask() -> Option<u64> {
    let asked = SKIP_ASK_MS.load(Ordering::Acquire);
    (asked != NO_SKIP_ASK).then(|| net_clock_ms().saturating_sub(asked))
}

pub(super) fn clear_hits() {
    HITS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub(super) fn hits_from(first: usize) -> Vec<FreeHit> {
    HITS.try_lock()
        .map(|hits| hits.iter().skip(first).copied().collect())
        .unwrap_or_default()
}

#[expect(unsafe_code, reason = "calls the original CRT free")]
extern "system" fn free_detour(block: *mut c_void) {
    if ARMED.load(Ordering::Relaxed) && !block.is_null() {
        let _ = panic::catch_unwind(|| check_freed_block(block as usize as u64));
    }
    let original = ORIGINAL_FREE.load(Ordering::Acquire);
    if original.is_null() {
        return;
    }
    // SAFETY: the trampoline continues into the original free, which has this signature.
    unsafe { core::mem::transmute::<*mut c_void, CrtFree>(original)(block) };
}

fn check_freed_block(block: u64) {
    let near = (0..WATCHED_RANGE_COUNT).any(|slot| may_overlap(block, range_at(slot)));
    if !near {
        return;
    }
    let Some(build) = HOOKED_BUILD.get() else {
        return;
    };
    let ranges: WatchedRanges = core::array::from_fn(range_at);
    let block_len = block_size(build, block);
    let Some(slot) = freed_slot(block, block_len, &ranges) else {
        return;
    };
    record_hit(build, block, block_len, slot, ranges[slot]);
}

fn range_at(slot: usize) -> WatchedRange {
    WatchedRange {
        start: RANGE_STARTS[slot].load(Ordering::Acquire),
        len: RANGE_LENS[slot].load(Ordering::Acquire),
    }
}

#[expect(
    unsafe_code,
    reason = "asks the CRT heap for the size of a block it is about to free"
)]
fn block_size(build: &VerifiedBuild, block: u64) -> Option<u64> {
    let heap = InProcessMemory::new(build)
        .read_u64(build.module_base() + CRT_HEAP_HANDLE_RVA)
        .ok()
        .filter(|heap| *heap != 0)?;
    // SAFETY: `block` is still allocated (the original free has not run yet) and `heap` is the
    // handle the game's free passes to HeapFree for it.
    let size = unsafe {
        HeapSize(
            heap as usize as *mut c_void,
            0,
            block as usize as *const c_void,
        )
    };
    (size != HEAP_SIZE_FAILED).then_some(size as u64)
}

#[expect(unsafe_code, reason = "captures the free's callers")]
fn record_hit(
    build: &VerifiedBuild,
    block: u64,
    block_len: Option<u64>,
    slot: usize,
    range: WatchedRange,
) {
    let mut frames = [ptr::null_mut::<c_void>(); CALLER_FRAMES_CAPTURED];
    // SAFETY: the buffer holds CALLER_FRAMES_CAPTURED pointers and the hash pointer may be null.
    let captured = unsafe {
        RtlCaptureStackBackTrace(
            0,
            CALLER_FRAMES_CAPTURED as u32,
            frames.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    let addresses = frames.map(|frame| frame as usize as u64);
    let captured = usize::from(captured).min(CALLER_FRAMES_CAPTURED);
    let hit = FreeHit {
        block,
        block_len,
        slot,
        range,
        ms_after_skip_ask: ms_after_skip_ask(),
        callers: exe_rvas(&addresses[..captured], build.module_base()),
    };
    // A free on another thread while the tick reads the hits drops this hit rather than wait.
    let Ok(mut hits) = HITS.try_lock() else {
        return;
    };
    if hits.len() < MAX_FREE_HITS_PER_WINDOW {
        hits.push(hit);
    }
}
