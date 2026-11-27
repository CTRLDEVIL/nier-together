use eframe::egui::{Rect, ScrollArea, Ui, UiBuilder, pos2};

use crate::app::Launcher;
use crate::app::motion::page_section;
use crate::app::pages::settings_game::draw_game_section;
use crate::app::pages::settings_updates::draw_updates_section;
use crate::app::pages::settings_window::draw_window_section;
use crate::app::session::{Session, SettingsSlot};

const SETTINGS_LEFT_SHARE: f32 = 532.0 / 1084.0;
const SETTINGS_COLUMN_GAP_PX: f32 = 48.0;
const SETTINGS_SECTION_GAP_PX: f32 = 34.0;
const SETTINGS_TOP_GAP_PX: f32 = 4.0;

pub(super) fn draw_settings<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    forms: &mut S::Forms,
) {
    let whole = ui.max_rect();
    let left_width = (whole.width() - SETTINGS_COLUMN_GAP_PX) * SETTINGS_LEFT_SHARE;
    let top = whole.top() + SETTINGS_TOP_GAP_PX;
    let left = Rect::from_min_max(
        pos2(whole.left(), top),
        pos2(whole.left() + left_width, whole.bottom()),
    );
    let right = Rect::from_min_max(
        pos2(left.right() + SETTINGS_COLUMN_GAP_PX, top),
        whole.right_bottom(),
    );
    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
        ScrollArea::vertical()
            .id_salt("settings-left")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                page_section(ui, 0, |ui| draw_game_section(ui, launcher));
                if S::has_settings_extra(SettingsSlot::BelowGame, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::BelowGame, ui, launcher, forms);
                }
            });
    });
    ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
        ScrollArea::vertical()
            .id_salt("settings-right")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                page_section(ui, 1, |ui| draw_updates_section(ui, launcher));
                if S::has_settings_extra(SettingsSlot::BelowUpdates, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::BelowUpdates, ui, launcher, forms);
                }
                ui.add_space(SETTINGS_SECTION_GAP_PX);
                page_section(ui, 4, |ui| draw_window_section(ui, launcher));
                if S::has_settings_extra(SettingsSlot::BelowWindow, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::BelowWindow, ui, launcher, forms);
                }
            });
    });
}
