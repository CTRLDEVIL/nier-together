mod arming;
mod ranges;
mod snapshot;
mod writer_watch;

pub use arming::{ArmingStep, FreeWatchArming};
pub use ranges::{
    CallerRvas, FreeHit, WatchedRange, WatchedRanges, exe_rvas, free_hit_line, freed_slot,
    may_overlap, mesh_list_cells, watched_name, watched_ranges,
};
pub use snapshot::{SnapshotChange, SnapshotWatch, snapshot_change_line};
pub use writer_watch::{
    WriterHit, WriterWatchSelfCheck, dr6_hits, dr7_with_write_watch, dr7_without_watch,
    register_mask, self_check_line, writer_hit_line,
};

pub const CRT_FREE_FUNCTION_RVA: u64 = 0x96_1D70;
pub const CRT_HEAP_HANDLE_RVA: u64 = 0x522_7DC0;
pub const DEFAULT_ALLOCATOR_VTABLE_RVA: u64 = 0xCE_9B48;
pub const GLOBAL_HEAP_ALLOCATOR_POINTER_RVAS: [u64; 2] = [0x15A_FD68, 0x15A_FD70];
pub const EXE_SPAN_BYTES: u64 = 0x0400_0000;
pub const FREE_WATCH_AFTER_SCENE_END_MS: u64 = 3_000;
pub const SNAPSHOT_AFTER_SKIP_ASK_MS: u64 = 2_000;
pub const FREE_BLOCK_LOOKBACK_BYTES: u64 = 0x10_0000;
pub const CALLER_RVAS_LOGGED: usize = 6;
pub const MESH_CELLS_WATCHED: usize = 6;
pub const BOOK_SLOT: usize = 0;
pub const LAYER_BUFFER_SLOT: usize = 1;
pub const FIRST_MESH_CELL_SLOT: usize = 2;
pub const WATCHED_RANGE_COUNT: usize = FIRST_MESH_CELL_SLOT + MESH_CELLS_WATCHED;
pub const BOOK_WATCHED_BYTES: u64 = 0x40;
pub const LAYER_BUFFER_WATCHED_BYTES: u64 = 0x40;
pub const MESH_CELL_WATCHED_BYTES: u64 = 0x10;
pub const PLAYER_MODEL_INSTANCE_OFFSET: u64 = 0x1590;
pub const PLAYER_LAYER_BUFFER_OFFSET: u64 = 0x8CB0;
pub const MODEL_INSTANCE_LIST_SENTINEL_OFFSET: u64 = 0x72A8;
pub const MODEL_INSTANCE_LIST_FIRST_CELL_OFFSET: u64 = 0x72B0;
pub const MESH_CELL_NEXT_OFFSET: u64 = 8;
pub const SMALLEST_REAL_ADDRESS: u64 = 0x1_0000;
pub const LARGEST_USER_ADDRESS: u64 = 0x7FFF_FFFF_FFFF;
pub const BOOK_DEBUG_REGISTER: usize = 0;
pub const MESH_CELL_DEBUG_REGISTER: usize = 1;
pub const MAX_FREE_HITS_PER_WINDOW: usize = 16;
pub const MAX_WRITER_HITS_PER_WINDOW: usize = 8;
