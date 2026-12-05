use std::collections::HashMap;

use kindred_hook::crash_report::{CrashFacts, CrashRegisters, ModuleSpot};
use replicant_game::crash_probe::{
    ANIM_LAYER_POSE_FUNCTION_END_RVA, ANIM_LAYER_POSE_FUNCTION_START_RVA, anim_layer_pose_lines,
    pose_function_contains,
};

const EXE_BASE: u64 = 0x1_4000_0000;
const FAULT_RVA: u64 = 0x3FE7E0;
const MANAGER_GLOBAL: u64 = EXE_BASE + 0x26F_84B0;
const LAYER: u64 = 0x2000_0000;
const STALE_CLIP: u64 = 0x7D9C_01B0;
const PLAYER: u64 = 0x4000_0000;
const MIXER: u64 = 0x5000_0000;
const LAYER_ARRAY: u64 = LAYER - 0x48;

fn facts(rva: u64, registers: Option<CrashRegisters>) -> CrashFacts {
    CrashFacts {
        code: 0xC000_0005,
        address: EXE_BASE + rva,
        thread_id: 996,
        game_thread_id: Some(972),
        registers,
        module: Some(ModuleSpot {
            name: "NieR Replicant ver.1.22474487139.exe".to_owned(),
            base: EXE_BASE,
        }),
        in_our_module: false,
        access: Some((0, u64::MAX)),
        last_chance: false,
        stack: Vec::new(),
    }
}

fn registers() -> CrashRegisters {
    CrashRegisters {
        rax: STALE_CLIP,
        rbx: LAYER,
        rcx: 7,
        rdx: 9,
        ..CrashRegisters::default()
    }
}

fn memory() -> HashMap<u64, u64> {
    HashMap::from([
        (LAYER + 0x20, STALE_CLIP),
        (LAYER + 0x18, 0x6000_0000),
        (LAYER + 0x30, 0),
        (MANAGER_GLOBAL + 0x10B0, PLAYER),
        (PLAYER + 0x40, MIXER),
        (MIXER + 0x10, LAYER_ARRAY),
    ])
}

fn lines_for(facts: &CrashFacts) -> Vec<String> {
    let memory = memory();
    anim_layer_pose_lines(facts, &|address| memory.get(&address).copied())
}

#[test]
fn the_probe_matches_only_the_pose_function_range() {
    assert!(pose_function_contains(ANIM_LAYER_POSE_FUNCTION_START_RVA));
    assert!(pose_function_contains(FAULT_RVA));
    assert!(!pose_function_contains(ANIM_LAYER_POSE_FUNCTION_END_RVA));
    assert!(!pose_function_contains(ANIM_LAYER_POSE_FUNCTION_START_RVA - 1));
}

#[test]
fn a_crash_elsewhere_adds_nothing() {
    assert!(lines_for(&facts(0x1000, Some(registers()))).is_empty());
    assert!(lines_for(&facts(FAULT_RVA, None)).is_empty());
}

#[test]
fn a_crash_in_the_pose_function_names_the_layer_the_clip_and_the_time_since_the_events() {
    let lines = lines_for(&facts(FAULT_RVA, Some(registers())));
    assert!(lines[0].contains("rax 0x7D9C01B0, rbx 0x20000000"));
    assert!(lines[1].contains("layer 0x20000000: clip (+0x20) 0x7D9C01B0"));
    assert!(lines[1].contains("skeleton (+0x18) 0x60000000"));
    assert!(lines[2].contains("the layer at 0x20000000"));
    assert!(lines[3].contains("the clip at 0x7D9C01B0"));
    assert!(lines.last().unwrap().contains("scene ended"));
    assert!(lines.last().unwrap().contains("level changed"));
}

#[test]
fn the_layer_is_the_register_whose_clip_is_the_one_the_fault_read() {
    let registers = CrashRegisters {
        rbx: 1,
        rcx: LAYER,
        ..registers()
    };
    let lines = lines_for(&facts(FAULT_RVA, Some(registers)));
    assert!(lines[1].contains("layer 0x20000000"));
}

#[test]
fn the_swapped_player_body_is_named_when_its_mixer_holds_the_layer() {
    let lines = lines_for(&facts(FAULT_RVA, Some(registers())));
    assert!(lines[4].contains("the swapped player body at 0x40000000"));
    assert!(lines[4].contains("mixer 0x50000000"));
}
