use kindred_launcher_core::proton::{self, OverrideError};

use crate::proton::USER_REG_BACKUP_SUFFIX;
use crate::steam::GameInstall;

pub fn add_override(game: &GameInstall) -> Result<bool, OverrideError> {
    proton::add_override(game, USER_REG_BACKUP_SUFFIX)
}

pub fn remove_override(game: &GameInstall) -> Result<bool, OverrideError> {
    proton::remove_override(game, USER_REG_BACKUP_SUFFIX)
}

pub fn remove_empty_override_keys(game: &GameInstall) -> Result<Vec<String>, OverrideError> {
    proton::remove_empty_override_keys(game, USER_REG_BACKUP_SUFFIX)
}
