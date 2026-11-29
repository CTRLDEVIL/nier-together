use std::sync::Arc;

use kindred_launcher::launcher::RestartRequest;
use kindred_net::IrohConfig;
use nt_launcher_core::{default_profile, iroh_factory};

use crate::app::{NetForms, NierLauncher, NierLauncherExt, Tab};
use crate::lobby::character_picked_in_lobby;
use crate::net::{LauncherCore, LauncherNet, StubNet};

pub fn new_forms(launcher: &mut NierLauncher, restart: &RestartRequest) -> NetForms {
    let tab = Tab::from_restart_value(restart.tab.as_deref());
    if restart.tab.is_some() {
        launcher.open_game(default_profile());
        launcher.screen = Tab::restart_screen(restart.tab.as_deref());
    }
    let core = match LauncherCore::for_game(
        launcher.profile,
        &launcher.effective_player_name(),
        iroh_factory(IrohConfig::for_game::<replicant_proto::Message>()),
    ) {
        Ok(core) => Some(Arc::new(core)),
        Err(error) => {
            launcher
                .log
                .push(format!("networking could not start: {error}"));
            None
        }
    };
    launcher.session.name_sent_to_core = launcher.effective_player_name();
    launcher.session.game_id_sent_to_core = launcher.profile.game_id;
    let session_options = launcher.config.game.session_options();
    if let Some(core) = &core {
        core.set_player_settings(launcher.player_settings());
        core.set_session_options(session_options);
    }
    launcher.session.link_port = core.as_ref().map(|core| core.link_port());
    let net: Arc<dyn LauncherNet> = match &core {
        Some(core) => core.clone(),
        None => Arc::new(StubNet),
    };
    launcher.session.core = core;
    let mut forms = NetForms::new(net);
    forms.tab = tab;
    forms.session_options = session_options;
    forms
}

pub fn run_frame(launcher: &mut NierLauncher, forms: &mut NetForms, now: f64) {
    forms.poll();
    if let Some(core) = launcher.session.core.clone() {
        let name = launcher.effective_player_name();
        if name != launcher.session.name_sent_to_core {
            core.set_player_name(&name);
            launcher.session.name_sent_to_core = name;
        }
        if launcher.profile.game_id != launcher.session.game_id_sent_to_core {
            core.set_game(launcher.profile);
            launcher.session.character_sent = None;
            launcher.session.game_id_sent_to_core = launcher.profile.game_id;
        }
        let events = core.drain_events();
        launcher.note_events(&events, &*forms.net);
        if !launcher.session.link.guest {
            forms.session_options = launcher.config.game.session_options();
        }
        launcher.session.link = core.link_status();
        launcher.follow_the_hosts_kind();
    }
    if let Some(guest) = &launcher.session.guest_core {
        guest.drain_events();
    }
    launcher.step_seat_round(&*forms.net, now);
    let ready = launcher.own_lobby_ready();
    if launcher.session.lobby_sent != Some(ready) {
        forms.net.send_lobby_ready(ready);
        launcher.session.lobby_sent = Some(ready);
    }
    if launcher.session.link.guest {
        let body = launcher.own_lobby_body();
        if launcher.session.body_sent != Some(body) {
            forms.net.send_lobby_body(body);
            launcher.session.body_sent = Some(body);
        }
    }
    if character_picked_in_lobby(launcher.profile, launcher.session.link.rules)
        && let Some(index) = launcher.own_character_index(launcher.session.link.guest)
        && launcher.session.character_sent != Some(index)
    {
        forms.net.send_lobby_character(index);
        launcher.session.character_sent = Some(index);
    }
    if launcher.take_quit_request() {
        forms.net.ask_game_to_quit();
    }
}

pub fn finish(launcher: &mut NierLauncher) {
    if let Some(core) = &launcher.session.core {
        core.shutdown();
    }
    if let Some(guest) = &launcher.session.guest_core {
        guest.shutdown();
    }
    launcher.release_game_link();
}
