use kindred_launcher_core::update::{
    Manifest, UpdateError, UpdatePlan, pick_files as pick_files_for,
};

use crate::nier_app::NIER_APP;

pub fn pick_files(manifest: &Manifest, platform: &str) -> Result<UpdatePlan, UpdateError> {
    pick_files_for(manifest, platform, NIER_APP.default_game().game_id())
}
