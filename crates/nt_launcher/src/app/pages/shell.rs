use eframe::egui::{self, Frame, Margin, Rect, Ui, UiBuilder, pos2};

use crate::app::Launcher;
use crate::app::Screen;
use crate::app::motion::{mark_page, set_motion};
use crate::app::pages::home::draw_home;
use crate::app::pages::logs::draw_logs;
use crate::app::pages::top_bar::{TOP_BAR_HEIGHT_PX, draw_home_bar, draw_logs_bar};
use crate::app::palette::ground;
use crate::app::parts::{DOUBLE_RULE_HEIGHT_PX, paint_double_rule, paint_grid_ground};
use crate::app::session::Session;

pub(super) const SIDE_GUTTER_PX: f32 = 24.0;
const PAGE_TOP_GAP_PX: f32 = 16.0;
const PAGE_BOTTOM_GAP_PX: f32 = 16.0;

pub fn draw<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, forms: &mut S::Forms) {
    crate::app::install_theme();
    set_motion(ui.ctx(), launcher.config.motion);
    if S::before_page(ui, launcher, forms) {
        return;
    }
    mark_page(ui, S::page_key(launcher, forms));
    egui::Panel::top("top-bar")
        .exact_size(TOP_BAR_HEIGHT_PX)
        .frame(bar_frame())
        .show_separator_line(false)
        .show(ui, |ui| match launcher.screen {
            Screen::Home => draw_home_bar(ui, launcher),
            Screen::Game => S::draw_game_bar(ui, launcher, forms),
            Screen::Logs => draw_logs_bar(ui, launcher),
        });
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(ground()))
        .show(ui, |ui| {
            let whole = ui.max_rect();
            let painter = ui.painter();
            paint_double_rule(
                painter,
                whole.left() + SIDE_GUTTER_PX..=whole.right() - SIDE_GUTTER_PX,
                whole.top(),
            );
            let ground = Rect::from_min_max(
                pos2(whole.left(), whole.top() + DOUBLE_RULE_HEIGHT_PX),
                whole.right_bottom(),
            );
            paint_grid_ground(painter, ground);
            let page = Rect::from_min_max(
                pos2(
                    ground.left() + SIDE_GUTTER_PX,
                    ground.top() + PAGE_TOP_GAP_PX,
                ),
                pos2(
                    ground.right() - SIDE_GUTTER_PX,
                    ground.bottom() - PAGE_BOTTOM_GAP_PX,
                ),
            );
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                match launcher.screen {
                    Screen::Home => draw_home(ui, launcher, forms),
                    Screen::Game => S::draw_game_page(ui, launcher, forms),
                    Screen::Logs => draw_logs(ui, launcher),
                }
            });
        });
    S::draw_overlays(ui, launcher, forms);
}

fn bar_frame() -> Frame {
    Frame::NONE
        .fill(ground())
        .inner_margin(Margin::symmetric(SIDE_GUTTER_PX as i8, 0))
}
