use eframe::egui::{RichText, Ui};

use crate::app::pages::campaign_lobby::{LobbyMenu, draw_campaign_lobby};
use crate::app::pages::lobby::{claim_mode, other_page_note, session_open};
use crate::app::palette::ink_muted;
use crate::app::style::body_font;
use crate::app::{NetForms, NierLauncher};
use crate::net::LOBBY_MODE_CONTINUE;

const NO_SAVES_NOTE: &str =
    "This game has no co-op saves in the launcher yet; start a campaign from New game.";

pub(super) fn draw_continue(ui: &mut Ui, launcher: &mut NierLauncher, forms: &mut NetForms) {
    let continues_in_the_game = launcher.profile.support.hook_runs_the_campaign_start;
    if !launcher.profile.support.saves && !continues_in_the_game {
        ui.label(
            RichText::new(NO_SAVES_NOTE)
                .font(body_font())
                .color(ink_muted()),
        );
        return;
    }
    if !claim_mode(launcher, forms, LOBBY_MODE_CONTINUE) {
        other_page_note(ui, launcher);
        return;
    }
    if !session_open(forms) {
        return;
    }
    let menu = if continues_in_the_game {
        LobbyMenu::NewestSave
    } else if launcher.session.link.guest {
        LobbyMenu::Campaign
    } else {
        LobbyMenu::Saves
    };
    draw_campaign_lobby(ui, launcher, forms, menu);
}
