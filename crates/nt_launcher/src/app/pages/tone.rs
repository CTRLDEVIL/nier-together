use eframe::egui::Color32;

use crate::app::palette::{ink, ink_muted, not_ready};
use crate::home::CardTone;

pub(super) fn tone_color(tone: CardTone) -> Color32 {
    match tone {
        CardTone::Good => ink(),
        CardTone::Warn | CardTone::Bad => not_ready(),
        CardTone::Muted => ink_muted(),
    }
}
