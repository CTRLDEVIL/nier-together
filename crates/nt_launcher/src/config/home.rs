use std::ffi::OsStr;
use std::path::PathBuf;

use kindred_launcher_core::config::{
    ConfigHome, migrate_app_folders as migrate_app_folders_of,
    open_config_home as open_config_home_in, process_config_home as process_config_home_of,
};

use crate::config::APP_DIR_NAME;
use crate::nier_app::NIER_APP;

pub fn process_config_home() -> Option<&'static ConfigHome> {
    process_config_home_of(&NIER_APP)
}

pub fn open_config_home(
    override_dir: Option<&OsStr>,
    platform_dir: Option<PathBuf>,
    lock_retries: u32,
) -> Option<ConfigHome> {
    open_config_home_in(APP_DIR_NAME, override_dir, platform_dir, lock_retries)
}

pub fn migrate_app_folders() {
    migrate_app_folders_of(&NIER_APP);
}
