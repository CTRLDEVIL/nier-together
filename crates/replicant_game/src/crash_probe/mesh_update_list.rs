use std::sync::OnceLock;

use kindred_hook::crash_report::{CrashFacts, CrashRegisters};

use super::readout::{ReadWord, address_text, field, hex_text};
use crate::heap_watch::{
    MESH_CELL_NEXT_OFFSET, MODEL_INSTANCE_LIST_FIRST_CELL_OFFSET,
    MODEL_INSTANCE_LIST_SENTINEL_OFFSET, PLAYER_MODEL_INSTANCE_OFFSET, SMALLEST_REAL_ADDRESS,
};

pub const MESH_UPDATE_FUNCTION_START_RVA: u64 = 0x48C10;
pub const MESH_UPDATE_FUNCTION_END_RVA: u64 = 0x496FA;
const RELEASED_RESOURCE_POINTER_OFFSET: u64 = 0x8;
const ASYNC_UPDATE_BYTE_OFFSET: u64 = 0x7545;
const NODE_ACTIVE_OFFSET: u64 = 0x30;
const NODE_CALLBACK_OFFSET: u64 = 0x58;
const NODE_NAME_HASH_OFFSET: u64 = 0x68;

static HEAP_WATCH_HISTORY_SOURCE: OnceLock<fn() -> Vec<String>> = OnceLock::new();

/// Gives the mesh probe the free watch hits and snapshot history to print at a crash.
pub fn set_heap_watch_history_source(source: fn() -> Vec<String>) {
    let _ = HEAP_WATCH_HISTORY_SOURCE.set(source);
}

pub fn mesh_update_list_lines(facts: &CrashFacts, read: ReadWord<'_>) -> Vec<String> {
    let (Some(registers), Some(exe)) = (facts.registers, facts.module.as_ref()) else {
        return Vec::new();
    };
    let rva = facts.address.wrapping_sub(exe.base);
    if !(MESH_UPDATE_FUNCTION_START_RVA..MESH_UPDATE_FUNCTION_END_RVA).contains(&rva) {
        return Vec::new();
    }
    let state = registers.rbx;
    let actor = state.wrapping_sub(PLAYER_MODEL_INSTANCE_OFFSET);
    let released = field(read, state, RELEASED_RESOURCE_POINTER_OFFSET);
    let sentinel = field(read, state, MODEL_INSTANCE_LIST_SENTINEL_OFFSET);
    let first_cell = field(read, state, MODEL_INSTANCE_LIST_FIRST_CELL_OFFSET);
    let async_byte = field(read, state, ASYNC_UPDATE_BYTE_OFFSET).map(|word| word & 0xFF);
    let mut lines = vec![format!(
        "crash: mesh update list: faulted at exe rva 0x{rva:X}; model instance 0x{state:X} (the actor's own at +0x{PLAYER_MODEL_INSTANCE_OFFSET:X}, actor 0x{actor:X} when it is an actor's), \
         resource pointer {} (0 means the model state was released), async update byte {}, list sentinel item {}, first cell {}",
        hex_text(released),
        hex_text(async_byte),
        hex_text(sentinel),
        hex_text(first_cell),
    )];
    lines.push(first_cell_line(first_cell, sentinel, read));
    lines.push(node_line(&registers, exe.base, read));
    if let Some(source) = HEAP_WATCH_HISTORY_SOURCE.get() {
        lines.extend(source());
    }
    lines
}

fn first_cell_line(first_cell: Option<u64>, sentinel: Option<u64>, read: ReadWord<'_>) -> String {
    let Some(cell) = first_cell.filter(|cell| *cell >= SMALLEST_REAL_ADDRESS) else {
        return String::from("crash: mesh update list: the first cell is not a real address");
    };
    let item = read(cell);
    let next = read(cell + MESH_CELL_NEXT_OFFSET);
    format!(
        "crash: mesh update list: first cell 0x{cell:X} holds item {} (sentinel {}) and next {}",
        hex_text(item),
        hex_text(sentinel),
        hex_text(next)
    )
}

fn node_line(registers: &CrashRegisters, exe_base: u64, read: ReadWord<'_>) -> String {
    let node = registers.rdi;
    let callback = field(read, node, NODE_CALLBACK_OFFSET);
    let active = field(read, node, NODE_ACTIVE_OFFSET).map(|word| word & 0xFFFF_FFFF);
    let hash = field(read, node, NODE_NAME_HASH_OFFSET).map(|word| word & 0xFFFF_FFFF);
    format!(
        "crash: mesh update list: bad cell 0x{:X} (the next link of the cell after node 0x{node:X}), node active {}, \
         name hash {}, callback {}",
        registers.r14,
        hex_text(active),
        hex_text(hash),
        address_text(callback, exe_base)
    )
}
