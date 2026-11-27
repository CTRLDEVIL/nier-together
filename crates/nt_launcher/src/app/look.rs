use eframe::egui::{Context, Visuals};
use kindred_launcher::theme::set_theme;

use crate::nier_app::NIER_THEME;

pub fn install_theme() {
    set_theme(&NIER_THEME);
}

pub fn apply_launcher_look(ctx: &Context) {
    install_theme();
    kindred_launcher::style::apply_launcher_look(ctx);
}

pub fn launcher_visuals() -> Visuals {
    install_theme();
    kindred_launcher::style::launcher_visuals()
}
