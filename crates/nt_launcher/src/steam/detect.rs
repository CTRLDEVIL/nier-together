use std::path::PathBuf;

use kindred_launcher_core::steam::detect_game as detect_game_in_dir;
use nt_launcher_core::GameProfile;

use crate::config::LauncherConfig;
use crate::steam::GameInstall;

pub fn detect_game<G>(
    profile: &'static GameProfile,
    config: &LauncherConfig<G>,
) -> Option<GameInstall> {
    detect_game_in_dir(profile, config.game_dir_for(profile).map(PathBuf::as_path))
}
