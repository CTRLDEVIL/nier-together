mod environment;

pub use environment::{character_environment, copy_environment, start_environment};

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
