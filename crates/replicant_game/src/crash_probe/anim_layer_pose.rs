use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, OnceLock};
use std::time::Instant;

use kindred_hook::crash_report::{CrashFacts, CrashRegisters};

use super::readout::{ReadWord, field, hex_text};
use crate::offsets::{
    PLAYABLE_MANAGER_GLOBAL_RVA, PLAYABLE_MANAGER_PLAYER_OFFSET,
};

pub const ANIM_LAYER_POSE_FUNCTION_START_RVA: u64 = 0x3FE7B0;
pub const ANIM_LAYER_POSE_FUNCTION_END_RVA: u64 = 0x3FE800;
const LAYER_CLIP_OFFSET: u64 = 0x20;
const LAYER_SKELETON_OFFSET: u64 = 0x18;
const LAYER_CLIP_CACHE_OFFSET: u64 = 0x30;
const LAYER_STRIDE_BYTES: u64 = 0x48;
const MIXER_LAYER_ARRAY_OFFSET: u64 = 0x10;
const MIXER_LAYER_COUNT_LIMIT: u64 = 0x40;
const DUMP_WORD_COUNT: u64 = 8;
const OWNER_SCAN_WORD_COUNT: u64 = 0x100;
const SMALLEST_REAL_ADDRESS: u64 = 0x1_0000;
const NEVER_MS: u64 = u64::MAX;

static EPOCH: LazyLock<Instant> = LazyLock::new(Instant::now);
static LAST_SCENE_END_MS: AtomicU64 = AtomicU64::new(NEVER_MS);
static LAST_PUPPET_DRAW_TOGGLE_MS: AtomicU64 = AtomicU64::new(NEVER_MS);
static LAST_LEVEL_CHANGE_MS: AtomicU64 = AtomicU64::new(NEVER_MS);
static OUR_ACTOR_SOURCE: OnceLock<fn() -> Vec<OurActor>> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OurActor {
    pub label: &'static str,
    pub address: u64,
}

pub fn set_our_actor_source(source: fn() -> Vec<OurActor>) {
    let _ = OUR_ACTOR_SOURCE.set(source);
}

pub fn note_scene_ended() {
    LAST_SCENE_END_MS.store(now_ms(), Ordering::Relaxed);
}

pub fn note_puppet_draw_toggled() {
    LAST_PUPPET_DRAW_TOGGLE_MS.store(now_ms(), Ordering::Relaxed);
}

pub fn note_level_changed() {
    LAST_LEVEL_CHANGE_MS.store(now_ms(), Ordering::Relaxed);
}

pub fn pose_function_contains(rva: u64) -> bool {
    (ANIM_LAYER_POSE_FUNCTION_START_RVA..ANIM_LAYER_POSE_FUNCTION_END_RVA).contains(&rva)
}

fn now_ms() -> u64 {
    u64::try_from(EPOCH.elapsed().as_millis()).unwrap_or(NEVER_MS - 1)
}

fn ago_text(what: &str, at_ms: u64, now_ms: u64) -> String {
    if at_ms == NEVER_MS {
        format!("{what} never")
    } else {
        format!("{what} {} ms ago", now_ms.saturating_sub(at_ms))
    }
}

pub fn anim_layer_pose_lines(facts: &CrashFacts, read: ReadWord<'_>) -> Vec<String> {
    let (Some(registers), Some(exe)) = (facts.registers, facts.module.as_ref()) else {
        return Vec::new();
    };
    let rva = facts.address.wrapping_sub(exe.base);
    if !pose_function_contains(rva) {
        return Vec::new();
    }
    let layer = layer_register(&registers, read);
    let clip = field(read, layer, LAYER_CLIP_OFFSET);
    let mut lines = vec![
        format!(
            "crash: anim layer pose: faulted at exe rva 0x{rva:X}; rax 0x{:X}, rbx 0x{:X}, rcx 0x{:X}, rdx 0x{:X}",
            registers.rax, registers.rbx, registers.rcx, registers.rdx
        ),
        format!(
            "crash: anim layer pose: layer 0x{layer:X}: clip (+0x20) {}, skeleton (+0x18) {}, clip cache (+0x30) {}",
            hex_text(clip),
            hex_text(field(read, layer, LAYER_SKELETON_OFFSET)),
            hex_text(field(read, layer, LAYER_CLIP_CACHE_OFFSET)),
        ),
        dump_line("layer", layer, read),
    ];
    if let Some(clip) = clip {
        lines.push(dump_line("clip", clip, read));
    }
    lines.push(owner_line(
        layer,
        exe.base + u64::from(PLAYABLE_MANAGER_GLOBAL_RVA),
        read,
    ));
    let now = now_ms();
    lines.push(format!(
        "crash: anim layer pose: {}; {}; {}",
        ago_text("scene ended", LAST_SCENE_END_MS.load(Ordering::Relaxed), now),
        ago_text(
            "puppet draw toggled",
            LAST_PUPPET_DRAW_TOGGLE_MS.load(Ordering::Relaxed),
            now
        ),
        ago_text(
            "level changed",
            LAST_LEVEL_CHANGE_MS.load(Ordering::Relaxed),
            now
        ),
    ));
    lines
}

fn layer_register(registers: &CrashRegisters, read: ReadWord<'_>) -> u64 {
    [
        registers.rbx,
        registers.rcx,
        registers.rdx,
        registers.rsi,
        registers.rdi,
    ]
    .into_iter()
    .find(|candidate| field(read, *candidate, LAYER_CLIP_OFFSET) == Some(registers.rax))
    .unwrap_or(registers.rbx)
}

fn dump_line(what: &str, base: u64, read: ReadWord<'_>) -> String {
    let words: Vec<String> = (0..DUMP_WORD_COUNT)
        .map(|index| hex_text(field(read, base, index * 8)))
        .collect();
    format!(
        "crash: anim layer pose: first 0x40 bytes of the {what} at 0x{base:X}: [{}]",
        words.join(", ")
    )
}

fn owner_line(layer: u64, manager_global: u64, read: ReadWord<'_>) -> String {
    let mut actors = OUR_ACTOR_SOURCE
        .get()
        .map_or_else(Vec::new, |source| source());
    let player = field(read, manager_global, PLAYABLE_MANAGER_PLAYER_OFFSET)
        .or_else(|| {
            read(manager_global).and_then(|manager| {
                field(read, manager, PLAYABLE_MANAGER_PLAYER_OFFSET)
            })
        })
        .filter(|player| *player >= SMALLEST_REAL_ADDRESS);
    actors.extend(player.map(|address| OurActor {
        label: "the swapped player body",
        address,
    }));
    let owners: Vec<String> = actors
        .iter()
        .filter_map(|actor| {
            owning_offset(actor.address, layer, read).map(|how| {
                format!("{} at 0x{:X} ({how})", actor.label, actor.address)
            })
        })
        .collect();
    if owners.is_empty() {
        format!(
            "crash: anim layer pose: the layer or its mixer is none of our {} actors' (scan of the first words and one pointer level)",
            actors.len()
        )
    } else {
        format!(
            "crash: anim layer pose: the layer belongs to {}",
            owners.join("; ")
        )
    }
}

fn owning_offset(actor: u64, layer: u64, read: ReadWord<'_>) -> Option<String> {
    (0..OWNER_SCAN_WORD_COUNT).find_map(|index| {
        let offset = index * 8;
        let word = field(read, actor, offset)?;
        if word == layer {
            return Some(format!("actor+0x{offset:X} is the layer"));
        }
        if word < SMALLEST_REAL_ADDRESS {
            return None;
        }
        let array = field(read, word, MIXER_LAYER_ARRAY_OFFSET)?;
        let into_array = layer.checked_sub(array)?;
        (into_array < LAYER_STRIDE_BYTES * MIXER_LAYER_COUNT_LIMIT
            && into_array % LAYER_STRIDE_BYTES == 0)
            .then(|| format!("actor+0x{offset:X} -> mixer 0x{word:X} whose layer array holds it"))
    })
}
