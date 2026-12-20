use crate::heap_watch::{
    BOOK_SLOT, BOOK_WATCHED_BYTES, CALLER_RVAS_LOGGED, EXE_SPAN_BYTES, FIRST_MESH_CELL_SLOT,
    FREE_BLOCK_LOOKBACK_BYTES, LARGEST_USER_ADDRESS, LAYER_BUFFER_SLOT, LAYER_BUFFER_WATCHED_BYTES,
    MESH_CELL_NEXT_OFFSET, MESH_CELL_WATCHED_BYTES, MESH_CELLS_WATCHED,
    MODEL_INSTANCE_LIST_FIRST_CELL_OFFSET, MODEL_INSTANCE_LIST_SENTINEL_OFFSET,
    SMALLEST_REAL_ADDRESS, WATCHED_RANGE_COUNT,
};

/// Bytes the free watch guards; an empty range (length 0) watches nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WatchedRange {
    pub start: u64,
    pub len: u64,
}

/// One range per slot: the book, the layer buffer, then the mesh list cells in list order.
pub type WatchedRanges = [WatchedRange; WATCHED_RANGE_COUNT];

/// Up to `CALLER_RVAS_LOGGED` addresses inside the game's exe, as rvas, kept without allocating
/// so an exception handler can fill one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CallerRvas {
    rvas: [u64; CALLER_RVAS_LOGGED],
    count: usize,
}

/// A watched range that a game free covered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreeHit {
    pub block: u64,
    pub block_len: Option<u64>,
    pub slot: usize,
    pub range: WatchedRange,
    pub ms_after_skip_ask: Option<u64>,
    pub callers: CallerRvas,
}

impl WatchedRange {
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    pub const fn end(self) -> u64 {
        self.start.saturating_add(self.len)
    }
}

impl CallerRvas {
    pub fn as_slice(&self) -> &[u64] {
        &self.rvas[..self.count]
    }

    pub fn text(&self) -> String {
        let rvas: Vec<String> = self
            .as_slice()
            .iter()
            .map(|rva| format!("0x{rva:X}"))
            .collect();
        format!("[{}]", rvas.join(", "))
    }
}

pub fn watched_name(slot: usize) -> String {
    match slot {
        BOOK_SLOT => String::from("the manager's book"),
        LAYER_BUFFER_SLOT => String::from("the player's layer buffer"),
        cell => format!(
            "the player's mesh list cell {}",
            cell.saturating_sub(FIRST_MESH_CELL_SLOT)
        ),
    }
}

/// The ranges to watch from the manager's book, the player's layer buffer and the player's mesh
/// list cells; a zero pointer leaves its slot empty.
pub fn watched_ranges(book: u64, layer_buffer: u64, mesh_cells: &[u64]) -> WatchedRanges {
    let range = |start: u64, len: u64| {
        if !is_real_address(start) {
            WatchedRange::default()
        } else {
            WatchedRange { start, len }
        }
    };
    let mut ranges = [WatchedRange::default(); WATCHED_RANGE_COUNT];
    ranges[BOOK_SLOT] = range(book, BOOK_WATCHED_BYTES);
    ranges[LAYER_BUFFER_SLOT] = range(layer_buffer, LAYER_BUFFER_WATCHED_BYTES);
    for (slot, cell) in ranges[FIRST_MESH_CELL_SLOT..]
        .iter_mut()
        .zip(mesh_cells.iter())
    {
        *slot = range(*cell, MESH_CELL_WATCHED_BYTES);
    }
    ranges
}

/// The first cells of the mesh list of `model_instance`, following next links until the list
/// comes back to its sentinel, a link is not a real address, or `MESH_CELLS_WATCHED` are found.
pub fn mesh_list_cells(model_instance: u64, read: &dyn Fn(u64) -> Option<u64>) -> Vec<u64> {
    let sentinel = model_instance + MODEL_INSTANCE_LIST_SENTINEL_OFFSET;
    let mut cells = Vec::new();
    let mut cell = read(model_instance + MODEL_INSTANCE_LIST_FIRST_CELL_OFFSET);
    while let Some(address) = cell {
        let ends = !is_real_address(address)
            || address == sentinel
            || cells.contains(&address)
            || cells.len() >= MESH_CELLS_WATCHED;
        if ends {
            break;
        }
        cells.push(address);
        cell = read(address + MESH_CELL_NEXT_OFFSET);
    }
    cells
}

/// The cheap first test of a freed block: it starts before the range's end and at most
/// `FREE_BLOCK_LOOKBACK_BYTES` before its start.
pub fn may_overlap(block: u64, range: WatchedRange) -> bool {
    !range.is_empty()
        && block < range.end()
        && block.saturating_add(FREE_BLOCK_LOOKBACK_BYTES) > range.start
}

/// The slot of the first watched range a freed block covers; with the block's length unknown,
/// only a block that starts inside a range counts.
pub fn freed_slot(block: u64, block_len: Option<u64>, ranges: &WatchedRanges) -> Option<usize> {
    ranges.iter().position(|range| {
        !range.is_empty()
            && match block_len {
                Some(len) => block < range.end() && range.start < block.saturating_add(len),
                None => (range.start..range.end()).contains(&block),
            }
    })
}

/// The addresses that fall inside the game's exe, as rvas, in order, at most
/// `CALLER_RVAS_LOGGED`.
pub fn exe_rvas(addresses: &[u64], exe_base: u64) -> CallerRvas {
    let mut callers = CallerRvas::default();
    for address in addresses {
        let rva = address.wrapping_sub(exe_base);
        if rva >= EXE_SPAN_BYTES {
            continue;
        }
        if callers.count == CALLER_RVAS_LOGGED {
            break;
        }
        callers.rvas[callers.count] = rva;
        callers.count += 1;
    }
    callers
}

pub fn free_hit_line(hit: &FreeHit) -> String {
    let len = hit.block_len.map_or_else(
        || String::from("size unknown"),
        |len| format!("0x{len:X} bytes"),
    );
    format!(
        "free watch: the game freed block 0x{:X} ({len}) over {} 0x{:X}..0x{:X}, {}; caller exe rvas {}",
        hit.block,
        watched_name(hit.slot),
        hit.range.start,
        hit.range.end(),
        after_skip_ask_text(hit.ms_after_skip_ask),
        hit.callers.text()
    )
}

fn is_real_address(address: u64) -> bool {
    (SMALLEST_REAL_ADDRESS..=LARGEST_USER_ADDRESS).contains(&address)
}

pub(super) fn after_skip_ask_text(ms: Option<u64>) -> String {
    ms.map_or_else(
        || String::from("no local skip ask in this window"),
        |ms| format!("{ms} ms after the local skip ask"),
    )
}
