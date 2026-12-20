use crate::heap_watch::ranges::after_skip_ask_text;
use crate::heap_watch::{
    BOOK_DEBUG_REGISTER, CallerRvas, MESH_CELL_DEBUG_REGISTER, SNAPSHOT_AFTER_SKIP_ASK_MS,
};

const DR7_CONTROL_FIRST_BIT: usize = 16;
const DR7_CONTROL_BITS_PER_REGISTER: usize = 4;
const DR7_CONTROL_MASK: u64 = 0b1111;
const DR7_ENABLE_BITS_PER_REGISTER: usize = 2;
const DR7_LENGTH_SHIFT_IN_CONTROL: u64 = 2;
const DR7_LOCAL_ENABLE_MASK: u64 = 0b11;
const DR7_LOCAL_ENABLE_BIT: u64 = 0b01;
const DR7_BREAK_ON_WRITE: u64 = 0b01;
const DR7_EIGHT_BYTE_LENGTH: u64 = 0b10;
const DR6_HIT_MASK: u64 = 0b1111;

/// Whether a data-write hardware watchpoint fires in this process, tried once at install.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterWatchSelfCheck {
    Fired { dr6_names_the_register: bool },
    NotFired,
    ContextRefused,
}

/// A write that one of the armed watchpoints caught.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriterHit {
    pub registers_hit: u8,
    pub rip: u64,
    pub rip_rva: Option<u64>,
    pub thread_id: u32,
    pub ms_after_skip_ask: Option<u64>,
    pub stack: CallerRvas,
}

/// `dr7` with debug register `register` set to break on an 8-byte write.
pub const fn dr7_with_write_watch(dr7: u64, register: usize) -> u64 {
    let control_shift = DR7_CONTROL_FIRST_BIT + register * DR7_CONTROL_BITS_PER_REGISTER;
    let control = DR7_BREAK_ON_WRITE | (DR7_EIGHT_BYTE_LENGTH << DR7_LENGTH_SHIFT_IN_CONTROL);
    let cleared = dr7_without_watch(dr7, register);
    cleared
        | (DR7_LOCAL_ENABLE_BIT << (register * DR7_ENABLE_BITS_PER_REGISTER))
        | (control << control_shift)
}

/// `dr7` with debug register `register` off and its control bits clear.
pub const fn dr7_without_watch(dr7: u64, register: usize) -> u64 {
    let control_shift = DR7_CONTROL_FIRST_BIT + register * DR7_CONTROL_BITS_PER_REGISTER;
    dr7 & !(DR7_LOCAL_ENABLE_MASK << (register * DR7_ENABLE_BITS_PER_REGISTER))
        & !(DR7_CONTROL_MASK << control_shift)
}

pub const fn register_mask(register: usize) -> u8 {
    1 << register
}

/// The debug registers among `ours` that DR6 says fired.
pub const fn dr6_hits(dr6: u64, ours: u8) -> u8 {
    (dr6 & DR6_HIT_MASK) as u8 & ours
}

pub fn self_check_line(check: WriterWatchSelfCheck) -> String {
    match check {
        WriterWatchSelfCheck::Fired {
            dr6_names_the_register,
        } => format!(
            "writer watch: self-check passed, a data-write hardware watchpoint fired on a test thread (DR6 named the register: {dr6_names_the_register}); from each local skip ask for {SNAPSHOT_AFTER_SKIP_ASK_MS} ms the book's first word and the first mesh list cell are watched on every game thread"
        ),
        WriterWatchSelfCheck::NotFired => String::from(
            "writer watch: self-check failed, the test write raised no hardware watchpoint here, so the writer watch is skipped this session",
        ),
        WriterWatchSelfCheck::ContextRefused => String::from(
            "writer watch: self-check failed, the test thread's debug registers could not be set, so the writer watch is skipped this session",
        ),
    }
}

pub fn writer_hit_line(hit: &WriterHit, book_word: u64, mesh_cell: u64) -> String {
    let mut written = Vec::new();
    if hit.registers_hit & register_mask(BOOK_DEBUG_REGISTER) != 0 {
        written.push(format!("the manager's book first word 0x{book_word:X}"));
    }
    if hit.registers_hit & register_mask(MESH_CELL_DEBUG_REGISTER) != 0 {
        written.push(format!("the player's mesh list cell 0 at 0x{mesh_cell:X}"));
    }
    if written.is_empty() {
        written.push(String::from(
            "a watched word (DR6 did not say which: the book's first word or mesh list cell 0)",
        ));
    }
    let rip = hit.rip_rva.map_or_else(
        || format!("0x{:X} (outside the game's exe)", hit.rip),
        |rva| format!("exe rva 0x{rva:X}"),
    );
    format!(
        "writer watch: {} written by the instruction just before {rip} on thread {}, {}; stack exe rvas {}",
        written.join(" and "),
        hit.thread_id,
        after_skip_ask_text(hit.ms_after_skip_ask),
        hit.stack.text()
    )
}
