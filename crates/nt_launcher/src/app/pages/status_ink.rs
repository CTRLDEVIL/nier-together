use eframe::egui::Color32;

use crate::app::palette::{not_ready, not_ready_on_sand, ready, ready_on_sand};
use crate::lobby::PlayerStatus;

/// Ready and in game read green-ish, every other status red-ish, on the ground or on a sand row.
pub(super) fn status_ink(status: PlayerStatus, on_sand: bool) -> Color32 {
    match (status.is_fine(), on_sand) {
        (true, false) => ready(),
        (true, true) => ready_on_sand(),
        (false, false) => not_ready(),
        (false, true) => not_ready_on_sand(),
    }
}
