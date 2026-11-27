use eframe::egui::{Context, Rect, Ui};

use nt_launcher_core::{ALL_PROFILES, GameProfile, default_profile};

use crate::app::motion::page_section;
use crate::app::pages::boot_console::draw_boot_console;
use crate::app::pages::continue_game::draw_continue;
use crate::app::pages::delete_saves_menu::draw_delete_saves_menu;
use crate::app::pages::ended_lobby::draw_ended_lobby;
use crate::app::pages::game_row::draw_game_row;
use crate::app::pages::lobby::session_open;
use crate::app::pages::map_dialog::draw_map_dialog;
use crate::app::pages::new_game::draw_new_game;
use crate::app::pages::nier_tabs::{
    Tab, follow_the_lobby_tab, follow_the_session_ends, on_a_lobby_tab,
};
use crate::app::pages::scale_up_dialog::draw_scale_up_dialog;
use crate::app::pages::settings::draw_settings;
use crate::app::pages::settings_in_game::draw_in_game_section;
use crate::app::pages::settings_saves::draw_saves_section;
use crate::app::pages::settings_start::draw_start_section;
use crate::app::pages::ticket_dialog::draw_ticket_dialog;
use crate::app::pages::top_bar::draw_top_bar;
use crate::app::session::{OwnGameState, Session, SettingsSlot};
use crate::app::{NetForms, NierLauncher, NierSession, Screen};
use crate::config::{LauncherConfig, NierSettings};
use crate::home::GameCard;
use crate::lobby::lobby_picks_character_id;

impl Session for NierSession {
    type Settings = NierSettings;
    type Forms = NetForms;
    type PageKey = (Screen, Tab, &'static str, bool);

    fn games() -> &'static [&'static GameProfile] {
        ALL_PROFILES
    }

    fn default_game() -> &'static GameProfile {
        default_profile()
    }

    fn start(config: &LauncherConfig<NierSettings>) -> Self {
        NierSession::new(config)
    }

    fn player_name(launcher: &NierLauncher) -> String {
        launcher.effective_player_name()
    }

    fn own_game_state(launcher: &NierLauncher) -> OwnGameState {
        OwnGameState {
            running: launcher.session.own_game_running,
            linked: launcher.session.link.game_linked,
        }
    }

    fn apply_settings(launcher: &mut NierLauncher) {
        launcher.apply_settings();
    }

    fn has_settings_extra(slot: SettingsSlot, launcher: &NierLauncher) -> bool {
        match slot {
            SettingsSlot::BelowGame => true,
            SettingsSlot::BelowUpdates => lobby_picks_character_id(launcher.profile),
            SettingsSlot::BelowWindow => launcher.profile.support.saves,
        }
    }

    fn draw_settings_extra(
        slot: SettingsSlot,
        ui: &mut Ui,
        launcher: &mut NierLauncher,
        forms: &mut NetForms,
    ) {
        match slot {
            SettingsSlot::BelowGame => {
                page_section(ui, 2, |ui| draw_in_game_section(ui, launcher, forms));
            }
            SettingsSlot::BelowUpdates => {
                page_section(ui, 3, |ui| draw_start_section(ui, launcher));
            }
            SettingsSlot::BelowWindow => {
                page_section(ui, 5, |ui| draw_saves_section(ui, launcher));
            }
        }
    }

    fn game_switch_allowed(&self) -> bool {
        !self.lobby_started && self.game_watch.is_none()
    }

    fn refresh(launcher: &mut NierLauncher) {
        launcher.refresh_saves();
    }

    fn poll_background(launcher: &mut NierLauncher) {
        launcher.poll_second_copy();
    }

    fn tick(launcher: &mut NierLauncher, now_seconds: f64, ctx: &Context) {
        if now_seconds - launcher.session.last_game_poll >= crate::app::GAME_POLL_SECONDS {
            launcher.session.last_game_poll = now_seconds;
            launcher.poll_game_process(now_seconds, ctx);
        }
        launcher.step_guest_wait(now_seconds);
        launcher.step_follow_host_game(now_seconds);
    }

    fn before_page(ui: &mut Ui, launcher: &mut NierLauncher, forms: &mut NetForms) -> bool {
        follow_the_session_ends(forms.tab, launcher, forms);
        if forms.console.is_some() {
            draw_boot_console(ui, launcher, forms);
            return true;
        }
        follow_the_lobby_tab(&mut forms.tab, launcher);
        forms.lobby_open = session_open(forms);
        if forms.lobby_open || launcher.screen != Screen::Game {
            forms.ended_lobby = None;
        }
        forms.ended = forms.ended_lobby.is_some() && on_a_lobby_tab(forms.tab);
        if !forms.lobby_open
            && !forms.ended
            && on_a_lobby_tab(forms.tab)
            && launcher.screen == Screen::Game
        {
            launcher.screen = Screen::Home;
        }
        false
    }

    fn page_key(launcher: &NierLauncher, forms: &NetForms) -> Self::PageKey {
        (
            launcher.screen,
            forms.tab,
            launcher.profile.game_id,
            forms.lobby_open || forms.ended,
        )
    }

    fn draw_game_bar(ui: &mut Ui, launcher: &mut NierLauncher, forms: &mut NetForms) {
        if forms.ended {
            draw_top_bar(ui, &mut forms.tab, launcher, &[]);
        } else {
            draw_top_bar(ui, &mut forms.tab, launcher, Tab::shown(forms.lobby_open));
        }
    }

    fn draw_game_page(ui: &mut Ui, launcher: &mut NierLauncher, forms: &mut NetForms) {
        match forms.tab {
            _ if forms.ended => draw_ended_lobby(ui, launcher, forms),
            Tab::NewGame => draw_new_game(ui, launcher, forms),
            Tab::Continue => draw_continue(ui, launcher, forms),
            Tab::Settings => draw_settings(ui, launcher, forms),
        }
    }

    fn home_switch_locked(launcher: &NierLauncher, forms: &NetForms) -> bool {
        !launcher.can_switch_game() || session_open(forms)
    }

    fn draw_home_row(
        ui: &mut Ui,
        rect: Rect,
        launcher: &mut NierLauncher,
        forms: &mut NetForms,
        card: &GameCard,
        switch_locked: bool,
    ) {
        draw_game_row(ui, rect, launcher, forms, card, switch_locked);
    }

    fn draw_overlays(ui: &mut Ui, launcher: &mut NierLauncher, forms: &mut NetForms) {
        let ended = forms.ended;
        if launcher.screen == Screen::Home && forms.join_dialog.is_some() {
            draw_ticket_dialog(ui, launcher, forms);
        }
        if forms.map_dialog_open {
            if launcher.screen == Screen::Game && forms.tab == Tab::NewGame && !ended {
                draw_map_dialog(ui, launcher, forms);
            } else {
                forms.map_dialog_open = false;
            }
        }
        if launcher.screen == Screen::Game
            && forms.tab == Tab::Continue
            && !ended
            && launcher.scale_up_offered()
        {
            draw_scale_up_dialog(ui, launcher, forms);
        }
        if launcher.screen == Screen::Home {
            draw_delete_saves_menu(ui, launcher, forms);
        } else {
            launcher.session.coop_save_menu = None;
        }
    }
}
