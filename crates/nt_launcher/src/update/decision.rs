use kindred_launcher_core::update::{OwnBuild, own_build as own_build_of};

use crate::nier_app::NIER_APP;

pub fn own_build() -> OwnBuild {
    own_build_of(&NIER_APP)
}
