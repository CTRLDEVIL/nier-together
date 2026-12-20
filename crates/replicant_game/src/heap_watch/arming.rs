use crate::heap_watch::{FREE_WATCH_AFTER_SCENE_END_MS, SNAPSHOT_AFTER_SKIP_ASK_MS};

/// What a frame or a skip ask changed about the free watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmingStep {
    Unchanged,
    ArmedAtSceneStart,
    ArmedAtSkipAsk,
    Disarmed,
}

/// When the free watch runs: from a scene start or a local skip ask until
/// `FREE_WATCH_AFTER_SCENE_END_MS` after the scene ends; the snapshot runs from the skip ask
/// for `SNAPSHOT_AFTER_SKIP_ASK_MS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FreeWatchArming {
    in_scene: bool,
    armed: bool,
    scene_ended_ms: Option<u64>,
    skip_ask_ms: Option<u64>,
}

impl FreeWatchArming {
    pub const fn new() -> Self {
        Self {
            in_scene: false,
            armed: false,
            scene_ended_ms: None,
            skip_ask_ms: None,
        }
    }

    pub fn observe(&mut self, in_scene: bool, now_ms: u64) -> ArmingStep {
        let started = in_scene && !self.in_scene;
        let ended = !in_scene && self.in_scene;
        self.in_scene = in_scene;
        if started {
            self.scene_ended_ms = None;
            if !self.armed {
                self.armed = true;
                return ArmingStep::ArmedAtSceneStart;
            }
            return ArmingStep::Unchanged;
        }
        if ended {
            self.scene_ended_ms = Some(now_ms);
        }
        let over = !in_scene
            && self.scene_ended_ms.is_some_and(|ended_ms| {
                now_ms.saturating_sub(ended_ms) >= FREE_WATCH_AFTER_SCENE_END_MS
            });
        if self.armed && over {
            self.armed = false;
            self.skip_ask_ms = None;
            return ArmingStep::Disarmed;
        }
        ArmingStep::Unchanged
    }

    pub fn note_skip_ask(&mut self, now_ms: u64) -> ArmingStep {
        self.skip_ask_ms = Some(now_ms);
        self.armed = true;
        if !self.in_scene {
            self.scene_ended_ms = Some(now_ms);
        }
        ArmingStep::ArmedAtSkipAsk
    }

    pub const fn armed(&self) -> bool {
        self.armed
    }

    pub fn ms_after_skip_ask(&self, now_ms: u64) -> Option<u64> {
        self.skip_ask_ms.map(|asked| now_ms.saturating_sub(asked))
    }

    pub fn snapshot_running(&self, now_ms: u64) -> bool {
        self.ms_after_skip_ask(now_ms)
            .is_some_and(|ms| ms <= SNAPSHOT_AFTER_SKIP_ASK_MS)
    }
}
