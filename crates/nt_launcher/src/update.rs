mod apply;
mod channel;
mod check;
mod decision;
mod fetch;
mod manifest;

pub use apply::{apply_hook_update, apply_update};
pub use channel::{build_config, own_channel_label, resolve_build_config};
pub use check::check_for_update;
pub use decision::own_build;
pub use fetch::{download_verified, http_get};
pub use kindred_launcher_core::update::{
    AvailableUpdate, BuildConfig, BuildInputs, Channel, FileKind, GameHook, HTTP_TIMEOUT_SECONDS,
    MANIFEST_SIGNATURE_SUFFIX, MAX_MANIFEST_BYTES, Manifest, ManifestFile, OLD_HOOK_DLL_SUFFIX,
    OwnBuild, RELEASE_CHANNEL_NAME, ReinstallDecision, SHORT_COMMIT_LENGTH, STAGING_DIR_NAME,
    UpdateError, UpdatePlan, base_url_of, channel_label, is_newer, new_name_or_old, parse_manifest,
    reinstall_decision, restore_hook_dll, short_commit, swap_in_hook_dll, untouched_install_line,
    verify_file, verify_manifest_signature, with_query,
};
pub use manifest::pick_files;

pub const DEV_UPDATE_URL_FROM_BUILD: Option<&str> = new_name_or_old(
    option_env!("NIERTOGETHER_UPDATE_URL"),
    option_env!("NIER_COOP_UPDATE_URL"),
);
pub const DEV_LOG_TOKEN_FROM_BUILD: Option<&str> = new_name_or_old(
    option_env!("NIERTOGETHER_LOG_TOKEN"),
    option_env!("NIER_COOP_LOG_TOKEN"),
);
pub const CHANNEL_FROM_BUILD: Option<&str> = new_name_or_old(
    option_env!("NIERTOGETHER_CHANNEL"),
    option_env!("NIER_COOP_CHANNEL"),
);
pub const VERSION_FROM_BUILD: Option<&str> = new_name_or_old(
    option_env!("NIERTOGETHER_VERSION"),
    option_env!("NIER_COOP_VERSION"),
);
pub const RELEASE_PUBLIC_KEY_HEX_FROM_BUILD: Option<&str> = new_name_or_old(
    option_env!("NIERTOGETHER_UPDATE_PUBLIC_KEY_HEX"),
    option_env!("NIER_COOP_UPDATE_PUBLIC_KEY_HEX"),
);
pub const RELEASE_UPDATE_URL: &str =
    "https://github.com/Jooty/nier-together/releases/latest/download/manifest.json";
pub const UPDATE_PUBLIC_KEY_HEX: &str =
    "f23861e82877ff5069ca9b864a32238624f05db56067a45e148f3a586be45cad";
pub const BUILD_COMMIT: &str = env!("NT_BUILD_COMMIT");
pub const BUILD_COMMIT_TIME_TEXT: &str = env!("NT_BUILD_COMMIT_TIME");
