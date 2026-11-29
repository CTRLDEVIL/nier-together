use eframe::egui::Ui;

use crate::app::{NetForms, NierLauncher};
use crate::net::{LOBBY_MODE_CONTINUE, NetState};

pub(super) fn session_open(forms: &NetForms) -> bool {
    !forms.closing_session()
        && !matches!(
            forms.net.status().state,
            NetState::Idle | NetState::Failed(_)
        )
}

pub(super) fn claim_mode(launcher: &mut NierLauncher, forms: &NetForms, mode: u8) -> bool {
    if launcher.session.lobby_mode == mode {
        return true;
    }
    // The host picks the kind of game inside the lobby until it starts; a guest's follows the host's.
    if !session_open(forms) || (!launcher.session.link.guest && !launcher.session.lobby_started) {
        launcher.session.lobby_mode = mode;
        return true;
    }
    false
}

pub(super) fn other_page_note(ui: &mut Ui, launcher: &NierLauncher) {
    ui.label(format!(
        "A lobby is open on the {} page.",
        ui_mode_name(launcher.session.lobby_mode)
    ));
}

fn ui_mode_name(mode: u8) -> &'static str {
    if mode == LOBBY_MODE_CONTINUE {
        "Continue"
    } else {
        "New game"
    }
}
