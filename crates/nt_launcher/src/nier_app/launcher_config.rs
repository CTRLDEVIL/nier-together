use kindred_launcher::setup::LauncherConfig;

use crate::DEV_BUILD;
use crate::app::NierSession;
use nt_theme::NIER_THEME;

use crate::nier_app::NIER_APP;

const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

pub fn nier_config() -> LauncherConfig<NierSession> {
    LauncherConfig {
        identity: &NIER_APP,
        theme: Some(&NIER_THEME),
        window_icon_png: WINDOW_ICON_PNG,
        dev_build: DEV_BUILD,
        new_session: NierSession::new,
    }
}
