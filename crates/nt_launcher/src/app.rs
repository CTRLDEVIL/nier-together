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
mod look;
mod pages;
pub use kindred_launcher::{motion, palette, parts, style, theme};
pub(crate) mod nier_launcher_ext;
mod nier_session;
pub(crate) mod nier_state;
mod window;

pub use console_facts::console_script;
pub use console_run::ConsoleRun;
pub use coop_save_menu::{CoopSaveMenu, CoopSaveMenuExt};
pub use ended_lobby::EndedLobby;
pub use events::{describe_event, event_log_line};
#[cfg(feature = "snapshots")]
pub use fixture::{
    draw_parts_sheet, fixture_campaign_card, fixture_card_without_seat, fixture_launcher,
};
pub use forms::NetForms;
pub use game_look::game_look;
pub use join_dialog::JoinDialog;
pub use kindred_launcher::launcher::{
    ActionReport, GAME_POLL_SECONDS, Launcher, LogUploader, OwnGameState, RESTART_TAB_ARGUMENT,
    RESTART_TAB_LOGS, RESTART_TAB_SETTINGS, RESTART_UPDATED_ARGUMENT, Role, Screen, Session,
    SettingsSlot, UpdateState, Updater, run_install, run_uninstall,
};
pub use kindred_launcher::parts::copy_line_id;
pub use kindred_launcher::style::heading_text;
pub use kindred_launcher::tasks::Task;
pub use kindred_ui_style::{GameLook, GameMark, TitleFace};
pub use lobby_failure::LobbyFailure;
pub use look::{apply_launcher_look, install_theme, launcher_visuals};
pub use nier_launcher_ext::NierLauncherExt;
pub use nier_session::{NierLauncher, NierSession};
pub use pages::{Tab, draw};

pub const WINDOW_TITLE: &str = "Nier Together";
pub const STEAM_RUN_URL_PREFIX: &str = "steam://rungameid/";
