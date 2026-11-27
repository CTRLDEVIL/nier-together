use std::hash::Hash;

use eframe::egui::{Context, Rect, Ui};

use crate::app::Launcher;
use crate::config::{GameSettings, LauncherConfig};
use crate::home::GameCard;
use nt_launcher_core::GameProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSlot {
    BelowGame,
    BelowUpdates,
    BelowWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnGameState {
    pub running: bool,
    pub linked: bool,
}

pub trait Session: Sized + 'static {
    type Settings: GameSettings;
    type Forms;
    type PageKey: Hash;

    fn games() -> &'static [&'static GameProfile];

    fn default_game() -> &'static GameProfile;

    fn start(config: &LauncherConfig<Self::Settings>) -> Self;

    fn player_name(launcher: &Launcher<Self>) -> String;

    fn own_game_state(launcher: &Launcher<Self>) -> OwnGameState;

    fn apply_settings(launcher: &mut Launcher<Self>);

    fn has_settings_extra(slot: SettingsSlot, launcher: &Launcher<Self>) -> bool;

    fn draw_settings_extra(
        slot: SettingsSlot,
        ui: &mut Ui,
        launcher: &mut Launcher<Self>,
        forms: &mut Self::Forms,
    );

    fn game_switch_allowed(&self) -> bool;

    fn refresh(launcher: &mut Launcher<Self>);

    fn poll_background(launcher: &mut Launcher<Self>);

    fn tick(launcher: &mut Launcher<Self>, now_seconds: f64, ctx: &Context);

    fn before_page(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms) -> bool;

    fn page_key(launcher: &Launcher<Self>, forms: &Self::Forms) -> Self::PageKey;

    fn draw_game_bar(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn draw_game_page(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn home_switch_locked(launcher: &Launcher<Self>, forms: &Self::Forms) -> bool;

    fn draw_home_row(
        ui: &mut Ui,
        rect: Rect,
        launcher: &mut Launcher<Self>,
        forms: &mut Self::Forms,
        card: &GameCard,
        switch_locked: bool,
    );

    fn draw_overlays(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);
}
