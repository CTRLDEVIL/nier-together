use std::collections::HashMap;

use replicant_game::heap_watch::{
    ArmingStep, BOOK_DEBUG_REGISTER, BOOK_SLOT, CALLER_RVAS_LOGGED, FIRST_MESH_CELL_SLOT, FreeHit,
    FreeWatchArming, LAYER_BUFFER_SLOT, MESH_CELL_DEBUG_REGISTER, MESH_CELLS_WATCHED,
    SnapshotWatch, WatchedRange, WriterHit, WriterWatchSelfCheck, dr6_hits, dr7_with_write_watch,
    dr7_without_watch, exe_rvas, free_hit_line, freed_slot, may_overlap, mesh_list_cells,
    register_mask, self_check_line, watched_ranges, writer_hit_line,
};

const EXE_BASE: u64 = 0x1_4000_0000;
const BOOK: u64 = 0xBD4F_9E20;
const LAYER_BUFFER: u64 = 0x7000_0000;
const MODEL_INSTANCE: u64 = 0xC57B_25A0 + 0x1590;
const CELL_A: u64 = 0x3000_0000;
const CELL_B: u64 = 0x3000_0100;

fn ranges() -> replicant_game::heap_watch::WatchedRanges {
    watched_ranges(BOOK, LAYER_BUFFER, &[CELL_A, CELL_B])
}

#[test]
fn the_ranges_cover_the_book_the_layer_buffer_and_each_cell() {
    let ranges = ranges();
    assert_eq!(
        ranges[BOOK_SLOT],
        WatchedRange {
            start: BOOK,
            len: 0x40
        }
    );
    assert_eq!(ranges[LAYER_BUFFER_SLOT].start, LAYER_BUFFER);
    assert_eq!(
        ranges[FIRST_MESH_CELL_SLOT + 1],
        WatchedRange {
            start: CELL_B,
            len: 0x10
        }
    );
    assert!(ranges[FIRST_MESH_CELL_SLOT + 2].is_empty());
}

#[test]
fn a_zero_pointer_watches_nothing() {
    let ranges = watched_ranges(0, 0, &[]);
    assert!(ranges.iter().all(|range| range.is_empty()));
    assert_eq!(freed_slot(0, Some(0x100), &ranges), None);
}

#[test]
fn the_mesh_list_walk_stops_at_the_sentinel() {
    let memory = HashMap::from([
        (MODEL_INSTANCE + 0x72B0, CELL_A),
        (CELL_A + 8, CELL_B),
        (CELL_B + 8, MODEL_INSTANCE + 0x72A8),
    ]);
    let cells = mesh_list_cells(MODEL_INSTANCE, &|address| memory.get(&address).copied());
    assert_eq!(cells, vec![CELL_A, CELL_B]);
}

#[test]
fn the_mesh_list_walk_stops_at_a_bad_link_and_at_the_cap() {
    let broken = HashMap::from([(MODEL_INSTANCE + 0x72B0, CELL_A), (CELL_A + 8, u64::MAX)]);
    let cells = mesh_list_cells(MODEL_INSTANCE, &|address| broken.get(&address).copied());
    assert_eq!(cells, vec![CELL_A]);
    let looping = HashMap::from([
        (MODEL_INSTANCE + 0x72B0, CELL_A),
        (CELL_A + 8, CELL_B),
        (CELL_B + 8, CELL_A),
    ]);
    let cells = mesh_list_cells(MODEL_INSTANCE, &|address| looping.get(&address).copied());
    assert_eq!(cells, vec![CELL_A, CELL_B]);
    let long: HashMap<u64, u64> = (0..20_u64)
        .map(|index| (CELL_A + index * 0x100 + 8, CELL_A + (index + 1) * 0x100))
        .chain([(MODEL_INSTANCE + 0x72B0, CELL_A)])
        .collect();
    let cells = mesh_list_cells(MODEL_INSTANCE, &|address| long.get(&address).copied());
    assert_eq!(cells.len(), MESH_CELLS_WATCHED);
}

#[test]
fn freeing_the_book_itself_hits_the_book() {
    assert!(may_overlap(BOOK, ranges()[BOOK_SLOT]));
    assert_eq!(freed_slot(BOOK, Some(0x2_0000), &ranges()), Some(BOOK_SLOT));
}

#[test]
fn freeing_a_block_that_holds_a_cell_hits_that_cell() {
    let block = CELL_B - 0x40;
    assert!(may_overlap(block, ranges()[FIRST_MESH_CELL_SLOT + 1]));
    assert_eq!(
        freed_slot(block, Some(0x50), &ranges()),
        Some(FIRST_MESH_CELL_SLOT + 1)
    );
}

#[test]
fn a_block_that_ends_before_the_range_misses() {
    let block = CELL_B - 0x40;
    assert_eq!(freed_slot(block, Some(0x40), &ranges()), None);
}

#[test]
fn a_block_far_from_every_range_fails_the_first_test() {
    assert!(!may_overlap(0x1000_0000, ranges()[BOOK_SLOT]));
    assert!(!may_overlap(BOOK + 0x40, ranges()[BOOK_SLOT]));
}

#[test]
fn with_its_size_unknown_only_a_block_starting_inside_counts() {
    assert_eq!(freed_slot(BOOK + 8, None, &ranges()), Some(BOOK_SLOT));
    assert_eq!(freed_slot(BOOK - 8, None, &ranges()), None);
}

#[test]
fn caller_rvas_keep_only_exe_addresses_up_to_the_cap() {
    let addresses = [
        0x7FFF_0000_1000,
        EXE_BASE + 0xE2870,
        EXE_BASE + 0x14D590,
        EXE_BASE + 1,
        EXE_BASE + 2,
        EXE_BASE + 3,
        EXE_BASE + 4,
        EXE_BASE + 5,
    ];
    let callers = exe_rvas(&addresses, EXE_BASE);
    assert_eq!(callers.as_slice().len(), CALLER_RVAS_LOGGED);
    assert_eq!(callers.as_slice()[..2], [0xE2870, 0x14D590]);
}

#[test]
fn a_free_hit_line_names_the_block_the_range_the_time_and_the_callers() {
    let hit = FreeHit {
        block: BOOK,
        block_len: Some(0x2_0000),
        slot: BOOK_SLOT,
        range: ranges()[BOOK_SLOT],
        ms_after_skip_ask: Some(1187),
        callers: exe_rvas(&[EXE_BASE + 0xE2870], EXE_BASE),
    };
    assert_eq!(
        free_hit_line(&hit),
        "free watch: the game freed block 0xBD4F9E20 (0x20000 bytes) over the manager's book 0xBD4F9E20..0xBD4F9E60, 1187 ms after the local skip ask; caller exe rvas [0xE2870]"
    );
}

#[test]
fn the_watch_arms_at_a_scene_start_and_disarms_three_seconds_after_its_end() {
    let mut arming = FreeWatchArming::new();
    assert_eq!(arming.observe(false, 0), ArmingStep::Unchanged);
    assert_eq!(arming.observe(true, 100), ArmingStep::ArmedAtSceneStart);
    assert!(arming.armed());
    assert_eq!(arming.observe(false, 1_000), ArmingStep::Unchanged);
    assert_eq!(arming.observe(false, 3_999), ArmingStep::Unchanged);
    assert!(arming.armed());
    assert_eq!(arming.observe(false, 4_000), ArmingStep::Disarmed);
    assert!(!arming.armed());
}

#[test]
fn a_new_scene_inside_the_tail_keeps_the_watch_armed() {
    let mut arming = FreeWatchArming::new();
    arming.observe(true, 0);
    arming.observe(false, 1_000);
    assert_eq!(arming.observe(true, 2_000), ArmingStep::Unchanged);
    assert_eq!(arming.observe(true, 9_000), ArmingStep::Unchanged);
    assert!(arming.armed());
}

#[test]
fn the_snapshot_runs_two_seconds_from_the_skip_ask() {
    let mut arming = FreeWatchArming::new();
    arming.observe(true, 0);
    assert_eq!(arming.note_skip_ask(10_000), ArmingStep::ArmedAtSkipAsk);
    assert!(arming.snapshot_running(10_000));
    assert!(arming.snapshot_running(12_000));
    assert!(!arming.snapshot_running(12_001));
    assert_eq!(arming.ms_after_skip_ask(11_187), Some(1_187));
}

#[test]
fn a_skip_ask_outside_a_scene_still_disarms_later() {
    let mut arming = FreeWatchArming::new();
    arming.note_skip_ask(500);
    assert!(arming.armed());
    assert_eq!(arming.observe(false, 3_500), ArmingStep::Disarmed);
    assert_eq!(arming.ms_after_skip_ask(3_500), None);
}

#[test]
fn the_snapshot_logs_only_the_first_change_of_each_range() {
    let mut watch = SnapshotWatch::new();
    let live = [0x48_u8, 0xEA, 0xC7, 0x40, 1, 0, 0, 0];
    let floats = [0, 0, 0x80, 0x3F, 0, 0, 0x80, 0x3F];
    assert_eq!(watch.observe(BOOK_SLOT, BOOK, Some(&live), Some(0)), None);
    assert_eq!(watch.observe(BOOK_SLOT, BOOK, Some(&live), Some(16)), None);
    let change = watch
        .observe(BOOK_SLOT, BOOK, Some(&floats), Some(1_190))
        .expect("the first change is reported");
    assert_eq!(change.old.as_deref(), Some(&live[..]));
    assert_eq!(change.new.as_deref(), Some(&floats[..]));
    assert_eq!(watch.observe(BOOK_SLOT, BOOK, None, Some(1_200)), None);
    let history = watch.history_lines();
    assert_eq!(history.len(), 2);
    assert_eq!(
        history[0],
        "snapshot: the manager's book 0xBD4F9E20 held [0000000140C7EA48] at the skip ask"
    );
    assert_eq!(
        history[1],
        "snapshot: the manager's book 0xBD4F9E20 first changed 1190 ms after the local skip ask: old [0000000140C7EA48] new [3F8000003F800000]"
    );
}

#[test]
fn a_restarted_snapshot_takes_a_new_baseline() {
    let mut watch = SnapshotWatch::new();
    watch.observe(BOOK_SLOT, BOOK, Some(&[1]), Some(0));
    watch.observe(BOOK_SLOT, BOOK, Some(&[2]), Some(5));
    watch.restart();
    assert_eq!(watch.observe(BOOK_SLOT, BOOK, Some(&[2]), Some(0)), None);
    assert_eq!(
        watch.history_lines().last().map(String::as_str),
        Some("snapshot: no watched range changed")
    );
}

#[test]
fn dr7_sets_an_eight_byte_write_watch_and_clears_it_again() {
    let dr7 = dr7_with_write_watch(0, BOOK_DEBUG_REGISTER);
    assert_eq!(dr7, 0x0009_0001);
    let both = dr7_with_write_watch(dr7, MESH_CELL_DEBUG_REGISTER);
    assert_eq!(both, 0x0099_0005);
    assert_eq!(dr7_without_watch(both, MESH_CELL_DEBUG_REGISTER), dr7);
    assert_eq!(dr7_without_watch(dr7, BOOK_DEBUG_REGISTER), 0);
}

#[test]
fn dr7_keeps_watches_that_are_not_ours() {
    let foreign = dr7_with_write_watch(0, 3);
    let ours = dr7_with_write_watch(foreign, BOOK_DEBUG_REGISTER);
    assert_eq!(dr7_without_watch(ours, BOOK_DEBUG_REGISTER), foreign);
}

#[test]
fn dr6_reports_only_our_registers() {
    let ours = register_mask(BOOK_DEBUG_REGISTER) | register_mask(MESH_CELL_DEBUG_REGISTER);
    assert_eq!(dr6_hits(0xFFFF_0FF2, ours), 0b10);
    assert_eq!(dr6_hits(0xFFFF_0FF8, ours), 0);
}

#[test]
fn the_self_check_says_what_happened() {
    assert!(
        self_check_line(WriterWatchSelfCheck::Fired {
            dr6_names_the_register: true
        })
        .starts_with("writer watch: self-check passed")
    );
    assert!(self_check_line(WriterWatchSelfCheck::NotFired).contains("skipped this session"));
    assert!(self_check_line(WriterWatchSelfCheck::ContextRefused).contains("could not be set"));
}

#[test]
fn a_writer_hit_line_names_the_word_the_instruction_and_the_thread() {
    let hit = WriterHit {
        registers_hit: register_mask(BOOK_DEBUG_REGISTER),
        rip: EXE_BASE + 0x95_A600,
        rip_rva: Some(0x95_A600),
        thread_id: 996,
        ms_after_skip_ask: Some(1_190),
        stack: exe_rvas(&[EXE_BASE + 0xE2870], EXE_BASE),
    };
    assert_eq!(
        writer_hit_line(&hit, BOOK, CELL_A),
        "writer watch: the manager's book first word 0xBD4F9E20 written by the instruction just before exe rva 0x95A600 on thread 996, 1190 ms after the local skip ask; stack exe rvas [0xE2870]"
    );
}

#[test]
fn a_writer_hit_without_dr6_bits_says_it_cannot_tell_which_word() {
    let hit = WriterHit {
        registers_hit: 0,
        rip: 0x7FFF_0000_0000,
        rip_rva: None,
        thread_id: 40,
        ms_after_skip_ask: None,
        stack: exe_rvas(&[], EXE_BASE),
    };
    let line = writer_hit_line(&hit, BOOK, CELL_A);
    assert!(line.contains("DR6 did not say which"));
    assert!(line.contains("0x7FFF00000000 (outside the game's exe)"));
    assert!(line.contains("no local skip ask in this window"));
}
