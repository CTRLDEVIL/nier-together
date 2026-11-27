use kindred_ui_style::GameLook;
use nt_launcher_core::GameProfile;

use super::theme::theme;

pub fn game_look(profile: &GameProfile) -> GameLook {
    theme().look_of(profile.game_id)
}
