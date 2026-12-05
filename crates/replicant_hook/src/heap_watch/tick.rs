use std::sync::{Mutex, OnceLock, PoisonError};

use replicant_game::GameMemory;
use replicant_game::heap_watch::{
    ArmingStep, BOOK_SLOT, BOOK_WATCHED_BYTES, FIRST_MESH_CELL_SLOT, FREE_WATCH_AFTER_SCENE_END_MS,
    FreeWatchArming, LAYER_BUFFER_SLOT, PLAYER_LAYER_BUFFER_OFFSET, PLAYER_MODEL_INSTANCE_OFFSET,
    SnapshotWatch, WATCHED_RANGE_COUNT, WatchedRange, WatchedRanges, free_hit_line,
    mesh_list_cells, snapshot_change_line, watched_name, watched_ranges,
};
use replicant_game::offsets::{
    PLAYABLE_MANAGER_BOOK_COMPANION_OFFSET, PLAYABLE_MANAGER_GLOBAL_RVA,
    PLAYABLE_MANAGER_PLAYER_OFFSET,
};

use crate::build_gate::VerifiedBuild;
use crate::diagnostics::log_line;
use crate::heap_watch::{free_hook, writer_watch};
use crate::memory::InProcessMemory;
use crate::net::net_clock_ms;

static HOOKED_BUILD: OnceLock<VerifiedBuild> = OnceLock::new();
static ARMING: Mutex<FreeWatchArming> = Mutex::new(FreeWatchArming::new());
static SNAPSHOT: Mutex<SnapshotWatch> = Mutex::new(SnapshotWatch::new());
static WINDOW: Mutex<Window> = Mutex::new(Window::new());

struct Window {
    ranges: WatchedRanges,
    free_hits_logged: usize,
    writer_hits_logged: usize,
    writer_armed: bool,
    allocator_route_logged: bool,
}

impl Window {
    const fn new() -> Self {
        Self {
            ranges: [WatchedRange { start: 0, len: 0 }; WATCHED_RANGE_COUNT],
            free_hits_logged: 0,
            writer_hits_logged: 0,
            writer_armed: false,
            allocator_route_logged: false,
        }
    }
}

pub(crate) fn install(build: VerifiedBuild) {
    if HOOKED_BUILD.set(build).is_err() {
        return;
    }
    free_hook::install(build);
    writer_watch::start(build.module_base());
    replicant_game::crash_probe::set_heap_watch_history_source(history_lines);
}

pub(crate) fn note_skip_ask() {
    let Some(build) = HOOKED_BUILD.get() else {
        return;
    };
    let now = net_clock_ms();
    let step = ARMING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .note_skip_ask(now);
    free_hook::note_skip_ask(now);
    arm(build, step);
}

pub(crate) fn tick(build: &VerifiedBuild, in_scene: bool) {
    if HOOKED_BUILD.get().is_none() {
        return;
    }
    let now = net_clock_ms();
    let (step, snapshot_running, ms_after_skip_ask) = {
        let mut arming = ARMING.lock().unwrap_or_else(PoisonError::into_inner);
        let step = arming.observe(in_scene, now);
        (
            step,
            arming.snapshot_running(now),
            arming.ms_after_skip_ask(now),
        )
    };
    match step {
        ArmingStep::ArmedAtSceneStart | ArmingStep::ArmedAtSkipAsk => arm(build, step),
        ArmingStep::Disarmed => disarm(),
        ArmingStep::Unchanged => {}
    }
    let mut window = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    if snapshot_running {
        take_snapshot(build, &window.ranges, ms_after_skip_ask);
    } else if window.writer_armed {
        window.writer_armed = false;
        writer_watch::request_disarm();
    }
    log_new_hits(&mut window);
}

fn arm(build: &VerifiedBuild, step: ArmingStep) {
    let ranges = read_ranges(build);
    free_hook::arm(&ranges);
    let mut window = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    if !window.allocator_route_logged {
        window.allocator_route_logged = true;
        free_hook::log_allocator_route(build);
    }
    window.ranges = ranges;
    let at = if step == ArmingStep::ArmedAtSkipAsk {
        SNAPSHOT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .restart();
        writer_watch::request_arm(ranges[BOOK_SLOT].start, ranges[FIRST_MESH_CELL_SLOT].start);
        window.writer_armed = true;
        window.writer_hits_logged = 0;
        "the local skip ask"
    } else {
        free_hook::clear_hits();
        window.free_hits_logged = 0;
        "a scene start"
    };
    let cells = ranges[FIRST_MESH_CELL_SLOT..]
        .iter()
        .filter(|range| !range.is_empty())
        .count();
    log_line(&format!(
        "free watch: armed at {at}, watching the manager's book 0x{:X}, the player's layer buffer 0x{:X} and {cells} mesh list cell(s) until {FREE_WATCH_AFTER_SCENE_END_MS} ms after the scene ends",
        ranges[BOOK_SLOT].start, ranges[LAYER_BUFFER_SLOT].start
    ));
}

fn disarm() {
    free_hook::disarm();
    let mut window = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    log_new_hits(&mut window);
    if window.writer_armed {
        window.writer_armed = false;
        writer_watch::request_disarm();
    }
    log_line(&format!(
        "free watch: disarmed {FREE_WATCH_AFTER_SCENE_END_MS} ms after the scene ended, {} watched block(s) freed in this window",
        window.free_hits_logged
    ));
}

fn read_ranges(build: &VerifiedBuild) -> WatchedRanges {
    let memory = InProcessMemory::new(build);
    let manager = build.module_base() + u64::from(PLAYABLE_MANAGER_GLOBAL_RVA);
    let read = |address: u64| memory.read_u64(address).ok();
    let book = read(manager + PLAYABLE_MANAGER_BOOK_COMPANION_OFFSET).unwrap_or(0);
    let Some(player) = read(manager + PLAYABLE_MANAGER_PLAYER_OFFSET).filter(|player| *player != 0)
    else {
        return watched_ranges(book, 0, &[]);
    };
    let layer_buffer = read(player + PLAYER_LAYER_BUFFER_OFFSET).unwrap_or(0);
    let cells = mesh_list_cells(player + PLAYER_MODEL_INSTANCE_OFFSET, &read);
    watched_ranges(book, layer_buffer, &cells)
}

fn take_snapshot(build: &VerifiedBuild, ranges: &WatchedRanges, ms_after_skip_ask: Option<u64>) {
    let memory = InProcessMemory::new(build);
    let mut snapshot = SNAPSHOT.lock().unwrap_or_else(PoisonError::into_inner);
    let mut buffer = [0_u8; BOOK_WATCHED_BYTES as usize];
    for (slot, range) in ranges.iter().enumerate() {
        if range.is_empty() {
            continue;
        }
        let len = usize::try_from(range.len).unwrap_or(0).min(buffer.len());
        let bytes = &mut buffer[..len];
        let read = memory.read(range.start, bytes).is_ok();
        let change = snapshot.observe(
            slot,
            range.start,
            read.then_some(&*bytes),
            ms_after_skip_ask,
        );
        if let Some(change) = change {
            log_line(&snapshot_change_line(&change));
        }
    }
}

fn log_new_hits(window: &mut Window) {
    for hit in free_hook::hits_from(window.free_hits_logged) {
        window.free_hits_logged += 1;
        log_line(&free_hit_line(&hit));
    }
    for line in writer_watch::hit_lines_from(window.writer_hits_logged) {
        window.writer_hits_logged += 1;
        log_line(&line);
    }
}

fn history_lines() -> Vec<String> {
    let mut lines: Vec<String> = free_hook::hits_from(0).iter().map(free_hit_line).collect();
    if lines.is_empty() {
        lines.push(String::from(
            "free watch: no watched block was freed in this window",
        ));
    }
    if let Ok(snapshot) = SNAPSHOT.try_lock() {
        lines.extend(snapshot.history_lines());
    }
    lines.extend(writer_watch::hit_lines_from(0));
    if let Ok(window) = WINDOW.try_lock() {
        lines.extend(
            window
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, range)| !range.is_empty())
                .map(|(slot, range)| {
                    format!(
                        "free watch: watched {} 0x{:X}..0x{:X}",
                        watched_name(slot),
                        range.start,
                        range.end()
                    )
                }),
        );
    }
    lines
}
