use replicant_game::scene_follow::{
    StaleSceneStart, is_scene_start, scene_start_run_by, start_already_ran,
};
use replicant_game::script_functions::FunctionsRan;

const UNDERGROUND_PHASE: u16 = 41;
const OTHER_PHASE: u16 = 42;
const A0050_START: &str = "EID_3100_a0050_01_Start";
const A0058_START: &str = "EID_3100_a0058_01_Start";
const A0058_END: &str = "EID_3100_a0058_01_End";
const A0065G_START: &str = "EID_3100_a0065g_01_Start";
const A0065G_END: &str = "EID_3100_a0065g_01_End";
const A0070_START: &str = "EID_3100_a0070_01_Start";
const A0085G_END: &str = "EID_3100_a0085g_End";
const A0090_START: &str = "EID_3100_a0090_01_Start";

fn ran(names: &[&str]) -> FunctionsRan {
    let mut starts = FunctionsRan::new();
    for name in names {
        starts.note(UNDERGROUND_PHASE, name);
    }
    starts
}

fn verdict(starts: &FunctionsRan, name: &str) -> Option<StaleSceneStart> {
    start_already_ran(UNDERGROUND_PHASE, name, starts)
}

#[test]
fn only_event_scene_starts_are_recorded() {
    assert!(is_scene_start(A0058_START));
    assert!(!is_scene_start(A0058_END));
    assert!(!is_scene_start(A0085G_END));
    assert!(!is_scene_start("LIB_EventStart"));
}

#[test]
fn a_wrapper_end_runs_the_start_its_body_calls() {
    assert_eq!(scene_start_run_by(A0085G_END), Some(A0090_START));
    assert_eq!(scene_start_run_by(A0058_START), Some(A0058_START));
    assert_eq!(scene_start_run_by(A0058_END), None);
    assert_eq!(scene_start_run_by(A0065G_END), None);
}

#[test]
fn the_8273_and_4a06_scene_follow_copy_after_the_callback_follow_copy_is_dropped() {
    let starts = ran(&[A0058_START]);
    assert_eq!(
        verdict(&starts, A0058_START),
        Some(StaleSceneStart::AlreadyRanHere)
    );
}

#[test]
fn the_4f94_scene_follow_wrapper_after_the_shared_function_start_is_dropped() {
    let starts = ran(&[A0070_START, A0090_START]);
    assert_eq!(
        verdict(&starts, A0085G_END),
        Some(StaleSceneStart::AlreadyRanHere)
    );
}

#[test]
fn the_02e4_own_trap_fire_of_the_wrapper_after_the_shared_function_start_is_dropped() {
    let starts = ran(&[A0058_START, A0065G_START, A0070_START, A0090_START]);
    assert_eq!(
        verdict(&starts, A0085G_END),
        Some(StaleSceneStart::AlreadyRanHere)
    );
}

#[test]
fn the_78ba_scene_follow_start_after_the_games_own_start_is_dropped() {
    let starts = ran(&[A0050_START]);
    assert_eq!(
        verdict(&starts, A0050_START),
        Some(StaleSceneStart::AlreadyRanHere)
    );
}

#[test]
fn the_wrapper_runs_when_its_start_has_not_run_yet() {
    let starts = ran(&[A0070_START]);
    assert_eq!(verdict(&starts, A0085G_END), None);
}

#[test]
fn a_restart_after_an_unplayed_end_runs_again() {
    let mut starts = ran(&[A0058_START]);
    assert!(starts.forget(A0058_START));
    assert_eq!(verdict(&starts, A0058_START), None);
    starts.note(UNDERGROUND_PHASE, A0058_START);
    assert_eq!(
        verdict(&starts, A0058_START),
        Some(StaleSceneStart::AlreadyRanHere)
    );
}

#[test]
fn a0065g_end_with_a0070_loaded_runs() {
    let starts = ran(&[A0065G_START]);
    assert_eq!(verdict(&starts, A0065G_END), None);
    assert_eq!(verdict(&starts, A0070_START), None);
}

#[test]
fn a_normal_start_then_end_both_run() {
    let mut starts = FunctionsRan::new();
    assert_eq!(verdict(&starts, A0058_START), None);
    starts.note(UNDERGROUND_PHASE, A0058_START);
    assert_eq!(verdict(&starts, A0058_END), None);
}

#[test]
fn a_start_from_another_phase_does_not_count() {
    let starts = ran(&[A0058_START]);
    assert_eq!(start_already_ran(OTHER_PHASE, A0058_START, &starts), None);
}
