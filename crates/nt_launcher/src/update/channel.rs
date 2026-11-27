use std::sync::OnceLock;

use kindred_launcher_core::update::{
    BuildConfig, BuildInputs, build_config as build_config_of, channel_label,
    resolve_build_config as resolve_build_config_for,
};

use crate::nier_app::NIER_APP;
use crate::update::{BUILD_COMMIT, RELEASE_UPDATE_URL};

pub fn resolve_build_config(inputs: BuildInputs, dev_public_key_hex: &str) -> BuildConfig {
    resolve_build_config_for(inputs, RELEASE_UPDATE_URL, dev_public_key_hex)
}

pub fn build_config() -> &'static BuildConfig {
    static CONFIG: OnceLock<BuildConfig> = OnceLock::new();
    CONFIG.get_or_init(|| build_config_of(&NIER_APP))
}

pub fn own_channel_label() -> String {
    channel_label(build_config(), BUILD_COMMIT)
}
