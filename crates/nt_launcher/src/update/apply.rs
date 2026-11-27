use std::path::Path;

use kindred_launcher_core::update::{AvailableUpdate, UpdateError};
use kindred_launcher_core::update::{
    apply_hook_update as apply_hook_update_to, apply_update as apply_update_to,
};

use crate::nier_app::NIER_APP;

pub fn apply_update(update: &AvailableUpdate, current_exe: &Path) -> Result<(), UpdateError> {
    apply_update_to(update, current_exe, NIER_APP.games)
}

pub fn apply_hook_update(update: &AvailableUpdate, current_exe: &Path) -> Result<(), UpdateError> {
    apply_hook_update_to(update, current_exe, NIER_APP.games)
}
