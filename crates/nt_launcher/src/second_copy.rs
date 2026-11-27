mod environment;
mod launch;

pub use environment::{character_environment, copy_environment, start_environment};
pub use kindred_launcher_core::second_copy::{
    CopyCommand, CopyExit, CopyOutput, EARLY_EXIT_SECONDS, LOGS_FOLDER_NAME, PROTON_SCRIPT_NAME,
    ProtonSetup, RUNTIME_ENTRY_POINT_NAME, SECOND_COPY_LOG_NAME, STEAM_LAUNCHER_SCRIPT_NAME,
    SecondCopy, TOOL_MANIFEST_NAME, build_command, copy_command, proton_script_from_config_info,
    required_tool_app_id, runtime_entry_point, steam_client_root,
};
pub use launch::start_second_copy;

pub const LINK_ENV: &str = "NIERTOGETHER_LINK";
pub const NAME_ENV: &str = "NIERTOGETHER_NAME";
pub const BOOT_SLOT_ENV: &str = "NIERTOGETHER_BOOT_SLOT";
pub const CHARACTER_ENV: &str = "NIERTOGETHER_CHARACTER";
pub const PARTNER_CHARACTER_ENV: &str = "NIERTOGETHER_PARTNER_CHARACTER";
pub const START_ENV: &str = "NIERTOGETHER_START";
pub const START_INDEX_ENV: &str = "NIERTOGETHER_START_INDEX";
pub const START_SLOT_ENV: &str = "NIERTOGETHER_START_SLOT";
pub const STORY_ENV: &str = "NIERTOGETHER_STORY";
pub const ROLE_ENV: &str = "NIERTOGETHER_ROLE";
pub const LOG_ENV: &str = "NIERTOGETHER_LOG";
pub const NEW_GAME_SLOT_ENV: &str = "NIERTOGETHER_NEW_GAME_SLOT";
pub const NEW_GAME_NAME_ENV: &str = "NIERTOGETHER_NEW_GAME_NAME";
pub const BLOCK_SAVES_ENV: &str = "NIERTOGETHER_BLOCK_SAVES";
