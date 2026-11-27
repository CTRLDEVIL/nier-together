mod actions;
mod console_facts;
mod console_run;
mod coop_save_menu;
mod ended_lobby;
mod events;
#[cfg(feature = "snapshots")]
mod fixture;
mod forms;
mod game_look;
mod join_dialog;
mod lobby_failure;
mod log_upload;
mod look;
mod pages;
pub use kindred_launcher::{motion, palette, parts, style, theme};
mod nier_session;
mod nier_state;
mod screen;
mod session;
mod state;
mod updates;
mod window;

pub use actions::{ActionReport, run_install, run_uninstall};
pub use console_facts::console_script;
pub use console_run::ConsoleRun;
pub use coop_save_menu::CoopSaveMenu;
pub use ended_lobby::EndedLobby;
pub use events::{describe_event, event_log_line};
#[cfg(feature = "snapshots")]
pub use fixture::{
    draw_parts_sheet, fixture_campaign_card, fixture_card_without_seat, fixture_launcher,
};
pub use forms::NetForms;
pub use game_look::game_look;
pub use join_dialog::JoinDialog;
pub use kindred_launcher::parts::copy_line_id;
pub use kindred_launcher::style::heading_text;
pub use kindred_launcher::tasks::Task;
pub use kindred_ui_style::{GameLook, GameMark, TitleFace};
pub use lobby_failure::LobbyFailure;
pub use log_upload::LogUploader;
pub use look::{apply_launcher_look, install_theme, launcher_visuals};
pub use nier_session::{NierLauncher, NierSession};
pub use nier_state::Role;
pub use pages::{Tab, draw};
pub use screen::Screen;
pub use session::Session;
pub use state::Launcher;
pub use updates::{
    RESTART_TAB_ARGUMENT, RESTART_TAB_LOGS, RESTART_TAB_SETTINGS, RESTART_UPDATED_ARGUMENT,
    UpdateState, Updater,
};
pub use window::run;

pub const WINDOW_TITLE: &str = "Nier Together";
pub const WINDOW_WIDTH: f32 = 1180.0;
pub const WINDOW_HEIGHT: f32 = 760.0;
pub const WINDOW_MIN_WIDTH: f32 = 900.0;
pub const WINDOW_MIN_HEIGHT: f32 = 600.0;
pub const STEAM_RUN_URL_PREFIX: &str = "steam://rungameid/";
pub const GAME_POLL_SECONDS: f64 = 2.0;
