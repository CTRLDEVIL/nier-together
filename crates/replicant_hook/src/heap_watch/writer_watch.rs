use core::ptr;
use std::panic;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::thread::{self, Thread};

use replicant_game::heap_watch::{
    BOOK_DEBUG_REGISTER, CALLER_RVAS_LOGGED, MAX_WRITER_HITS_PER_WINDOW, MESH_CELL_DEBUG_REGISTER,
    WriterHit, WriterWatchSelfCheck, dr6_hits, dr7_with_write_watch, dr7_without_watch, exe_rvas,
    register_mask, self_check_line, writer_hit_line,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, EXCEPTION_SINGLE_STEP, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, CONTEXT_DEBUG_REGISTERS_AMD64,
    EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_POINTERS, GetThreadContext, SetThreadContext,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetCurrentThreadId, GetCurrentThreadStackLimits, OpenThread, ResumeThread,
    SuspendThread, THREAD_GET_CONTEXT, THREAD_SET_CONTEXT, THREAD_SUSPEND_RESUME,
};

use crate::diagnostics::log_line;
use crate::heap_watch::free_hook::ms_after_skip_ask;

const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
const VECTORED_HANDLER_RUNS_FIRST: u32 = 1;
const REQUEST_NONE: u8 = 0;
const REQUEST_ARM: u8 = 1;
const REQUEST_DISARM: u8 = 2;
const SUSPEND_FAILED: u32 = u32::MAX;
const TRAP_FLAG: u32 = 0x100;
const QWORD_ALIGNMENT_MASK: u64 = 7;
const STACK_WORDS_SCANNED: usize = 96;
const NO_SKIP_ASK: u64 = u64::MAX;
const HIT_REGISTERS: usize = 0;
const HIT_RIP: usize = 1;
const HIT_THREAD: usize = 2;
const HIT_SKIP_MS: usize = 3;
const HIT_STACK_COUNT: usize = 4;
const HIT_FIRST_STACK_RVA: usize = 5;
const HIT_WORDS: usize = HIT_FIRST_STACK_RVA + CALLER_RVAS_LOGGED;

static EXE_BASE: AtomicU64 = AtomicU64::new(0);
static WORKER: OnceLock<Thread> = OnceLock::new();
static WORKS: AtomicBool = AtomicBool::new(false);
static REQUEST: AtomicU8 = AtomicU8::new(REQUEST_NONE);
static ARMED: AtomicBool = AtomicBool::new(false);
static BOOK_WORD: AtomicU64 = AtomicU64::new(0);
static MESH_CELL: AtomicU64 = AtomicU64::new(0);
static SELF_CHECK_TARGET: AtomicU64 = AtomicU64::new(0);
static SELF_CHECK_THREAD: AtomicU32 = AtomicU32::new(0);
static SELF_CHECK_GO: AtomicBool = AtomicBool::new(false);
static SELF_CHECK_FIRED: AtomicBool = AtomicBool::new(false);
static SELF_CHECK_DR6_NAMED: AtomicBool = AtomicBool::new(false);
static HIT_COUNT: AtomicUsize = AtomicUsize::new(0);
static HIT_READY: [AtomicBool; MAX_WRITER_HITS_PER_WINDOW] =
    [const { AtomicBool::new(false) }; MAX_WRITER_HITS_PER_WINDOW];
static HITS: [[AtomicU64; HIT_WORDS]; MAX_WRITER_HITS_PER_WINDOW] =
    [const { [const { AtomicU64::new(0) }; HIT_WORDS] }; MAX_WRITER_HITS_PER_WINDOW];

/// Starts the worker that runs the self-check and later sets the debug registers of the game's
/// threads; a thread cannot set its own, so the tick only posts requests to it.
pub(super) fn start(exe_base: u64) {
    EXE_BASE.store(exe_base, Ordering::Release);
    let worker = thread::Builder::new()
        .name("writer-watch".to_owned())
        .spawn(run_worker);
    match worker {
        Ok(handle) => {
            let _ = WORKER.set(handle.thread().clone());
        }
        Err(_) => log_line("writer watch: the worker thread did not start, the watch is off"),
    }
}

pub(super) fn request_arm(book_word: u64, mesh_cell: u64) {
    if !WORKS.load(Ordering::Acquire) {
        return;
    }
    BOOK_WORD.store(book_word, Ordering::Release);
    MESH_CELL.store(mesh_cell, Ordering::Release);
    for ready in &HIT_READY {
        ready.store(false, Ordering::Release);
    }
    HIT_COUNT.store(0, Ordering::Release);
    post(REQUEST_ARM);
}

pub(super) fn request_disarm() {
    if WORKS.load(Ordering::Acquire) {
        post(REQUEST_DISARM);
    }
}

pub(super) fn hit_lines_from(first: usize) -> Vec<String> {
    let count = HIT_COUNT
        .load(Ordering::Acquire)
        .min(MAX_WRITER_HITS_PER_WINDOW);
    let exe_base = EXE_BASE.load(Ordering::Acquire);
    let book_word = BOOK_WORD.load(Ordering::Acquire);
    let mesh_cell = MESH_CELL.load(Ordering::Acquire);
    (first..count)
        .take_while(|index| HIT_READY[*index].load(Ordering::Acquire))
        .map(|index| writer_hit_line(&read_hit(index, exe_base), book_word, mesh_cell))
        .collect()
}

fn post(request: u8) {
    REQUEST.store(request, Ordering::Release);
    if let Some(worker) = WORKER.get() {
        worker.unpark();
    }
}

#[expect(unsafe_code, reason = "registers a vectored exception handler")]
fn run_worker() {
    // SAFETY: the handler matches the Win32 signature and never unwinds (panics are caught).
    unsafe {
        AddVectoredExceptionHandler(VECTORED_HANDLER_RUNS_FIRST, Some(single_step_handler));
    }
    let check = run_self_check();
    log_line(&self_check_line(check));
    if !matches!(check, WriterWatchSelfCheck::Fired { .. }) {
        return;
    }
    WORKS.store(true, Ordering::Release);
    loop {
        thread::park();
        match REQUEST.swap(REQUEST_NONE, Ordering::AcqRel) {
            REQUEST_ARM => arm_all_threads(),
            REQUEST_DISARM => disarm_all_threads(),
            _ => {}
        }
    }
}

fn run_self_check() -> WriterWatchSelfCheck {
    let helper = thread::Builder::new()
        .name("writer-watch-check".to_owned())
        .spawn(|| {
            // SAFETY: GetCurrentThreadId has no preconditions.
            #[expect(unsafe_code, reason = "reads this thread's id")]
            let id = unsafe { GetCurrentThreadId() };
            SELF_CHECK_THREAD.store(id, Ordering::Release);
            while !SELF_CHECK_GO.load(Ordering::Acquire) {
                thread::park();
            }
            SELF_CHECK_TARGET.store(1, Ordering::SeqCst);
        });
    let Ok(helper) = helper else {
        return WriterWatchSelfCheck::ContextRefused;
    };
    let mut id = SELF_CHECK_THREAD.load(Ordering::Acquire);
    while id == 0 {
        thread::yield_now();
        id = SELF_CHECK_THREAD.load(Ordering::Acquire);
    }
    let target = SELF_CHECK_TARGET.as_ptr() as usize as u64;
    let set = with_suspended_thread(id, |context| {
        context.Dr0 = target;
        context.Dr7 = dr7_with_write_watch(context.Dr7, BOOK_DEBUG_REGISTER);
    });
    SELF_CHECK_GO.store(true, Ordering::Release);
    helper.thread().unpark();
    let _ = helper.join();
    if !set {
        return WriterWatchSelfCheck::ContextRefused;
    }
    if SELF_CHECK_FIRED.load(Ordering::Acquire) {
        WriterWatchSelfCheck::Fired {
            dr6_names_the_register: SELF_CHECK_DR6_NAMED.load(Ordering::Acquire),
        }
    } else {
        WriterWatchSelfCheck::NotFired
    }
}

fn arm_all_threads() {
    let book_word = BOOK_WORD.load(Ordering::Acquire);
    let mesh_cell = MESH_CELL.load(Ordering::Acquire);
    let watchable = |address: u64| address != 0 && address & QWORD_ALIGNMENT_MASK == 0;
    ARMED.store(true, Ordering::Release);
    let (set, refused) = for_every_other_thread(|context| {
        if watchable(book_word) {
            context.Dr0 = book_word;
            context.Dr7 = dr7_with_write_watch(context.Dr7, BOOK_DEBUG_REGISTER);
        }
        if watchable(mesh_cell) {
            context.Dr1 = mesh_cell;
            context.Dr7 = dr7_with_write_watch(context.Dr7, MESH_CELL_DEBUG_REGISTER);
        }
    });
    log_line(&format!(
        "writer watch: armed on {set} game threads ({refused} refused): the manager's book first word 0x{book_word:X}, the player's mesh list cell 0 at 0x{mesh_cell:X}"
    ));
}

fn disarm_all_threads() {
    let (set, refused) = for_every_other_thread(|context| {
        context.Dr7 = dr7_without_watch(
            dr7_without_watch(context.Dr7, BOOK_DEBUG_REGISTER),
            MESH_CELL_DEBUG_REGISTER,
        );
        context.Dr0 = 0;
        context.Dr1 = 0;
    });
    ARMED.store(false, Ordering::Release);
    log_line(&format!(
        "writer watch: disarmed on {set} game threads ({refused} refused), {} hit(s) in this window",
        HIT_COUNT.load(Ordering::Acquire)
    ));
}

#[expect(
    unsafe_code,
    reason = "lists this process's threads through the toolhelp API"
)]
fn for_every_other_thread(change: impl Fn(&mut CONTEXT)) -> (usize, usize) {
    // SAFETY: plain Win32 calls; the snapshot handle is checked and closed, and the entry's size
    // field is set as the API requires.
    let ids = unsafe {
        let own_process = GetCurrentProcessId();
        let own_thread = GetCurrentThreadId();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return (0, 0);
        }
        let mut ids = Vec::new();
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..THREADENTRY32::default()
        };
        let mut more = Thread32First(snapshot, &raw mut entry) != 0;
        while more {
            if entry.th32OwnerProcessID == own_process && entry.th32ThreadID != own_thread {
                ids.push(entry.th32ThreadID);
            }
            more = Thread32Next(snapshot, &raw mut entry) != 0;
        }
        CloseHandle(snapshot);
        ids
    };
    let set = ids
        .iter()
        .filter(|id| with_suspended_thread(**id, &change))
        .count();
    (set, ids.len() - set)
}

#[expect(
    unsafe_code,
    reason = "sets another thread's debug registers while it is suspended"
)]
fn with_suspended_thread(id: u32, change: impl Fn(&mut CONTEXT)) -> bool {
    // SAFETY: the thread is suspended between SuspendThread and ResumeThread, and nothing in
    // between allocates, so a lock it holds cannot stall this thread; the handle is closed.
    unsafe {
        let handle: HANDLE = OpenThread(
            THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_SET_CONTEXT,
            0,
            id,
        );
        if handle.is_null() {
            return false;
        }
        if SuspendThread(handle) == SUSPEND_FAILED {
            CloseHandle(handle);
            return false;
        }
        let mut context = CONTEXT {
            ContextFlags: CONTEXT_DEBUG_REGISTERS_AMD64,
            ..CONTEXT::default()
        };
        let set = GetThreadContext(handle, &raw mut context) != 0 && {
            change(&mut context);
            context.ContextFlags = CONTEXT_DEBUG_REGISTERS_AMD64;
            SetThreadContext(handle, &raw const context) != 0
        };
        ResumeThread(handle);
        CloseHandle(handle);
        set
    }
}

#[expect(
    unsafe_code,
    reason = "reads and edits the exception context the system passed"
)]
extern "system" fn single_step_handler(info: *mut EXCEPTION_POINTERS) -> i32 {
    panic::catch_unwind(|| {
        // SAFETY: the system passes valid exception pointers to every vectored handler; both
        // pointers are checked before use.
        unsafe {
            if info.is_null() {
                return EXCEPTION_CONTINUE_SEARCH;
            }
            let record = (*info).ExceptionRecord;
            let context = (*info).ContextRecord;
            if record.is_null()
                || context.is_null()
                || (*record).ExceptionCode != EXCEPTION_SINGLE_STEP
            {
                return EXCEPTION_CONTINUE_SEARCH;
            }
            judge_single_step(&mut *context)
        }
    })
    .unwrap_or(EXCEPTION_CONTINUE_SEARCH)
}

#[expect(unsafe_code, reason = "reads this thread's id")]
fn judge_single_step(context: &mut CONTEXT) -> i32 {
    let ours = register_mask(BOOK_DEBUG_REGISTER) | register_mask(MESH_CELL_DEBUG_REGISTER);
    let hits = dr6_hits(context.Dr6, ours);
    // SAFETY: GetCurrentThreadId has no preconditions.
    let thread = unsafe { GetCurrentThreadId() };
    if thread == SELF_CHECK_THREAD.load(Ordering::Acquire)
        && !SELF_CHECK_FIRED.load(Ordering::Acquire)
    {
        SELF_CHECK_DR6_NAMED.store(hits != 0, Ordering::Release);
        SELF_CHECK_FIRED.store(true, Ordering::Release);
        context.Dr6 = 0;
        return EXCEPTION_CONTINUE_EXECUTION;
    }
    // Without DR6 bits a trap with the trap flag clear and our watch enabled is still ours.
    let our_watch_on = dr7_without_watch(
        dr7_without_watch(context.Dr7, BOOK_DEBUG_REGISTER),
        MESH_CELL_DEBUG_REGISTER,
    ) != context.Dr7;
    let ours_without_dr6 = hits == 0 && context.EFlags & TRAP_FLAG == 0 && our_watch_on;
    if !ARMED.load(Ordering::Acquire) || !(hits != 0 || ours_without_dr6) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    record_hit(context, hits, thread);
    context.Dr6 = 0;
    EXCEPTION_CONTINUE_EXECUTION
}

#[expect(unsafe_code, reason = "reads this thread's own stack words")]
fn record_hit(context: &CONTEXT, registers: u8, thread: u32) {
    let index = HIT_COUNT.fetch_add(1, Ordering::AcqRel);
    if index >= MAX_WRITER_HITS_PER_WINDOW {
        return;
    }
    let mut low = 0_usize;
    let mut high = 0_usize;
    // SAFETY: both out pointers point at locals.
    unsafe { GetCurrentThreadStackLimits(&raw mut low, &raw mut high) };
    let mut words = [0_u64; STACK_WORDS_SCANNED];
    let rsp = usize::try_from(context.Rsp).unwrap_or(0);
    for (index, word) in words.iter_mut().enumerate() {
        let address = rsp + index * size_of::<u64>();
        if address < low || address + size_of::<u64>() > high {
            break;
        }
        // SAFETY: the address lies inside this thread's own committed stack, between the stack
        // pointer and the stack's base.
        *word = unsafe { ptr::read_volatile(address as *const u64) };
    }
    let exe_base = EXE_BASE.load(Ordering::Acquire);
    let stack = exe_rvas(&words, exe_base);
    let slot = &HITS[index];
    slot[HIT_REGISTERS].store(u64::from(registers), Ordering::Relaxed);
    slot[HIT_RIP].store(context.Rip, Ordering::Relaxed);
    slot[HIT_THREAD].store(u64::from(thread), Ordering::Relaxed);
    slot[HIT_SKIP_MS].store(
        ms_after_skip_ask().unwrap_or(NO_SKIP_ASK),
        Ordering::Relaxed,
    );
    slot[HIT_STACK_COUNT].store(stack.as_slice().len() as u64, Ordering::Relaxed);
    for (offset, rva) in stack.as_slice().iter().enumerate() {
        slot[HIT_FIRST_STACK_RVA + offset].store(*rva, Ordering::Relaxed);
    }
    HIT_READY[index].store(true, Ordering::Release);
}

fn read_hit(index: usize, exe_base: u64) -> WriterHit {
    let slot = &HITS[index];
    let word = |field: usize| slot[field].load(Ordering::Acquire);
    let count = usize::try_from(word(HIT_STACK_COUNT))
        .unwrap_or(0)
        .min(CALLER_RVAS_LOGGED);
    let stack_addresses: Vec<u64> = (0..count)
        .map(|offset| word(HIT_FIRST_STACK_RVA + offset) + exe_base)
        .collect();
    let rip = word(HIT_RIP);
    let rip_rva = exe_rvas(&[rip], exe_base).as_slice().first().copied();
    let skip_ms = word(HIT_SKIP_MS);
    WriterHit {
        registers_hit: u8::try_from(word(HIT_REGISTERS)).unwrap_or(0),
        rip,
        rip_rva,
        thread_id: u32::try_from(word(HIT_THREAD)).unwrap_or(0),
        ms_after_skip_ask: (skip_ms != NO_SKIP_ASK).then_some(skip_ms),
        stack: exe_rvas(&stack_addresses, exe_base),
    }
}
