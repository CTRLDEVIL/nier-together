mod overrides;

pub use kindred_launcher_core::proton::{
    DLL_OVERRIDE_VALUE, OverrideError, environ_uses_prefix, exe_defaults_key,
    find_proton_files_dir, key_is_empty, override_is_set, override_key, override_keys,
    prefix_is_busy,
};
pub use overrides::{add_override, remove_empty_override_keys, remove_override};

pub const USER_REG_BACKUP_SUFFIX: &str = "replicant-coop.bak";
