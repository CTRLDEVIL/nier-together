use std::path::PathBuf;

use kindred_launcher_core::config::{
    cache_dir as cache_dir_of, config_dir as config_dir_of, config_path as config_path_of,
    data_dir as data_dir_of,
};

use crate::nier_app::NIER_APP;

pub fn config_dir() -> Option<PathBuf> {
    config_dir_of(&NIER_APP)
}

pub fn config_path() -> Option<PathBuf> {
    config_path_of(&NIER_APP)
}

pub fn cache_dir() -> Option<PathBuf> {
    cache_dir_of(&NIER_APP)
}

pub fn data_dir() -> Option<PathBuf> {
    data_dir_of(&NIER_APP)
}
