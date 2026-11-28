use kindred_launcher_core::update::BuildInputs;
use kindred_launcher_core::{AppIdentity, GameProfile};
use nt_launcher_core::{AUTOMATA, REPLICANT};
use replicant_proto::NIER_ENV_PREFIXES;

use crate::config::{APP_DIR_NAME, OLD_APP_DIR_NAMES};
use crate::proton::USER_REG_BACKUP_SUFFIX;
use crate::update::{
    BUILD_COMMIT, BUILD_COMMIT_TIME_TEXT, CHANNEL_FROM_BUILD, DEV_LOG_TOKEN_FROM_BUILD,
    DEV_UPDATE_URL_FROM_BUILD, RELEASE_PUBLIC_KEY_HEX_FROM_BUILD, RELEASE_UPDATE_URL,
    UPDATE_PUBLIC_KEY_HEX, VERSION_FROM_BUILD,
};

static NIER_GAMES: [&dyn GameProfile; 2] = [&REPLICANT, &AUTOMATA];

pub static NIER_APP: AppIdentity = AppIdentity {
    display_name: "Nier Together",
    launcher_version: env!("CARGO_PKG_VERSION"),
    app_dir_name: APP_DIR_NAME,
    old_app_dir_names: &OLD_APP_DIR_NAMES,
    env_prefixes: NIER_ENV_PREFIXES,
    user_agent_name: "niertogether-launcher",
    user_reg_backup_suffix: USER_REG_BACKUP_SUFFIX,
    log_bundle_title: "niertogether log bundle",
    github_repo: "Jooty/nier-together",
    release_update_url: RELEASE_UPDATE_URL,
    update_public_key_hex: UPDATE_PUBLIC_KEY_HEX,
    build_inputs: BuildInputs {
        channel: CHANNEL_FROM_BUILD,
        version: VERSION_FROM_BUILD,
        dev_update_url: DEV_UPDATE_URL_FROM_BUILD,
        dev_log_token: DEV_LOG_TOKEN_FROM_BUILD,
        release_public_key_hex: RELEASE_PUBLIC_KEY_HEX_FROM_BUILD,
    },
    build_commit: BUILD_COMMIT,
    build_commit_time_text: BUILD_COMMIT_TIME_TEXT,
    games: &NIER_GAMES,
};
