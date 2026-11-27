use kindred_launcher_core::update::{
    AvailableUpdate, OwnBuild, UpdateError, check_for_update as check_for_update_of,
};

use crate::nier_app::NIER_APP;

pub fn check_for_update(
    manifest_url: &str,
    public_key_hex: &str,
    own: &OwnBuild,
    platform: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    check_for_update_of(
        manifest_url,
        public_key_hex,
        own,
        platform,
        NIER_APP.default_game().game_id(),
        &NIER_APP.user_agent(),
    )
}
