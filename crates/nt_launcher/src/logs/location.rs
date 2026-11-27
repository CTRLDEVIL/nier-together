use std::path::PathBuf;

use kindred_launcher_core::logs::logs_dir as logs_dir_of;

use crate::nier_app::NIER_APP;

pub fn logs_dir() -> Option<PathBuf> {
    logs_dir_of(&NIER_APP)
}
