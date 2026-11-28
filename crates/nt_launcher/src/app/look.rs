use eframe::egui::{Context, Visuals};

use crate::nier_app::nier_config;

pub fn install_theme() {
    nier_config().install();
}

pub fn apply_launcher_look(ctx: &Context) {
    install_theme();
    kindred_launcher::style::apply_launcher_look(ctx);
}

pub fn launcher_visuals() -> Visuals {
    install_theme();
    kindred_launcher::style::launcher_visuals()
}
