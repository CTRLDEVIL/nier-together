mod home;
mod paths;
mod store;

pub use home::{migrate_app_folders, open_config_home, process_config_home};
pub use kindred_launcher::saved::{GameSettings, SavedConfig};
pub use kindred_launcher_core::config::{
    CONFIG_FILE_NAME, ConfigHome, ConfigRole, FolderMove, LOCK_FILE_NAME, LOCK_RETRY_COUNT,
    LOCK_RETRY_PAUSE_MS, SECOND_LAUNCHER_DIR_NAME, move_folder, move_old_folders_into,
    plan_folder_move,
};
pub use paths::{cache_dir, config_dir, config_path, data_dir};
pub use store::{LauncherConfig, NierSettings};

pub const APP_DIR_NAME: &str = "niertogether";
pub const OLD_APP_DIR_NAMES: [&str; 2] = ["nier-coop", "replicant-coop"];
