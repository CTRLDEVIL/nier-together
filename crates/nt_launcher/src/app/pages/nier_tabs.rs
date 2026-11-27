use nt_launcher_core::{AfterSessionEnd, after_session_end, session_end_log_line};

use crate::app::{
    EndedLobby, LobbyFailure, NetForms, NierLauncher, RESTART_TAB_LOGS, RESTART_TAB_SETTINGS,
    Screen,
};
use crate::net::LOBBY_MODE_CONTINUE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    NewGame,
    Continue,
    Settings,
}

impl Tab {
    pub const ALL: [(Tab, &'static str); 3] = [
        (Tab::NewGame, "New game"),
        (Tab::Continue, "Continue"),
        (Tab::Settings, "Settings"),
    ];

    pub const WITHOUT_A_LOBBY: [(Tab, &'static str); 1] = [(Tab::Settings, "Settings")];

    /// The tabs the game page shows: all three in a lobby, only Settings without one. Logs are the
    /// launcher's, reached from home.
    pub fn shown(lobby_open: bool) -> &'static [(Tab, &'static str)] {
        if lobby_open {
            &Tab::ALL
        } else {
            &Tab::WITHOUT_A_LOBBY
        }
    }

    pub fn from_restart_value(value: Option<&str>) -> Tab {
        match value {
            Some(RESTART_TAB_SETTINGS) => Tab::Settings,
            _ => Tab::NewGame,
        }
    }

    /// The screen a restarted launcher opens on: the launcher's Logs when asked for them, else the game page.
    pub fn restart_screen(value: Option<&str>) -> Screen {
        match value {
            Some(RESTART_TAB_LOGS) => Screen::Logs,
            _ => Screen::Game,
        }
    }
}

pub(super) fn lobby_tab(kind: u8) -> Tab {
    if kind == LOBBY_MODE_CONTINUE {
        Tab::Continue
    } else {
        Tab::NewGame
    }
}

pub(super) fn on_a_lobby_tab(tab: Tab) -> bool {
    matches!(tab, Tab::NewGame | Tab::Continue)
}

pub(super) fn follow_the_session_ends(tab: Tab, launcher: &mut NierLauncher, forms: &mut NetForms) {
    let on_lobby_page =
        forms.console.is_none() && launcher.screen == Screen::Game && on_a_lobby_tab(tab);
    for (cause, last_seen) in std::mem::take(&mut launcher.session.session_ends) {
        let after = after_session_end(cause, on_lobby_page, last_seen.guest);
        launcher.log.push(session_end_log_line(cause, after));
        let reason = cause.reason_line().map(str::to_owned);
        if let Some(reason) = reason.clone() {
            forms.lobby_failure = Some(LobbyFailure {
                game_id: launcher.profile.game_id,
                reason,
            });
        }
        match after {
            AfterSessionEnd::Home => launcher.screen = Screen::Home,
            AfterSessionEnd::StayPut => {}
            AfterSessionEnd::EndedLobby => {
                forms.ended_lobby = Some(EndedLobby {
                    reason: reason.unwrap_or_default(),
                    last_seen,
                });
            }
        }
    }
}

pub(super) fn follow_the_lobby_tab(tab: &mut Tab, launcher: &mut NierLauncher) {
    if !matches!(*tab, Tab::NewGame | Tab::Continue) {
        return;
    }
    let Some(kind) = launcher.session.tab_to_follow.take() else {
        return;
    };
    *tab = lobby_tab(kind);
}
