use std::path::PathBuf;

use eframe::egui::Context;

use nt_launcher_core::GameProfile;

use crate::app::actions::ledger_path;
use crate::app::session::Session;
use crate::app::{
    GAME_POLL_SECONDS, LogUploader, Screen, Task, Updater, run_install, run_uninstall,
};
use crate::config::data_dir;
use crate::config::{ConfigRole, LauncherConfig, config_path, process_config_home};
use crate::home::{BannerArtStore, GameCard, build_card};
use crate::install::{ModStatus, game_running, open_url};
use crate::logs::{LAUNCHER_LOG_BEFORE_ROLE, LogWriter, logs_dir};
use crate::saves::format_stamp;
use crate::second_copy::LOGS_FOLDER_NAME;
use crate::steam::GameInstall;
use crate::update::BUILD_COMMIT;

const MAX_LOG_LINES: usize = 5000;

pub struct Launcher<S: Session> {
    pub config: LauncherConfig<S::Settings>,
    pub profile: &'static GameProfile,
    pub screen: Screen,
    pub cards: Vec<GameCard>,
    pub banner_art: BannerArtStore,
    pub game: Option<GameInstall>,
    pub dll_source: Option<PathBuf>,
    pub mod_status: ModStatus,
    pub any_game_running: bool,
    pub log: Vec<String>,
    pub export_note: Option<String>,
    pub override_text: String,
    pub work: Option<Task<crate::app::ActionReport>>,
    pub updater: Updater,
    pub log_uploader: LogUploader,
    pub(super) log_writer: Option<LogWriter>,
    pub(super) log_written: usize,
    pub session: S,
}

impl<S: Session> Launcher<S> {
    pub fn load() -> Self {
        let config = config_path()
            .map(|path| LauncherConfig::load(&path))
            .unwrap_or_default();
        let log_writer = logs_dir()
            .and_then(|dir| LogWriter::start(&dir, LAUNCHER_LOG_BEFORE_ROLE, BUILD_COMMIT).ok());
        let mut launcher = Self::from_parts(config, log_writer);
        launcher.log_config_home();
        launcher.refresh();
        launcher
    }

    pub(crate) fn from_parts(
        config: LauncherConfig<S::Settings>,
        log_writer: Option<LogWriter>,
    ) -> Self {
        crate::app::install_theme();
        let launcher_started_at = std::time::SystemTime::now();
        let profile = S::default_game();
        let override_text = config
            .game_dir_for(profile)
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let session = S::start(&config);
        Self {
            config,
            profile,
            screen: Screen::Home,
            cards: Vec::new(),
            banner_art: BannerArtStore::default(),
            game: None,
            dll_source: None,
            mod_status: ModStatus::NotInstalled,
            any_game_running: false,
            log: Vec::new(),
            export_note: None,
            override_text,
            work: None,
            updater: Updater::default(),
            log_uploader: LogUploader::new(launcher_started_at),
            log_writer,
            log_written: 0,
            session,
        }
    }

    pub fn refresh(&mut self) {
        let ledger = ledger_path();
        self.cards = S::games()
            .iter()
            .map(|profile| build_card(profile, &self.config, ledger.as_deref()))
            .collect();
        let active = self
            .cards
            .iter()
            .find(|card| card.profile.game_id == self.profile.game_id)
            .cloned();
        self.game = active.as_ref().and_then(|card| card.install.clone());
        self.dll_source = active.as_ref().and_then(|card| card.dll_source.clone());
        self.mod_status = active.map_or(ModStatus::NotInstalled, |card| card.mod_status);
        self.any_game_running = game_running(self.profile);
        S::refresh(self);
    }

    pub fn tick(&mut self, now_seconds: f64, ctx: &Context) {
        if let Some(report) = self.work.as_ref().and_then(Task::try_take) {
            self.work = None;
            if let Some(path) = report.fetched_dll.clone() {
                self.dll_source = Some(path);
            }
            self.log.extend(report.lines);
            self.refresh();
        }
        self.banner_art.load_new_cards(&self.cards, ctx);
        self.tick_updates(ctx);
        self.tick_log_upload(ctx);
        S::poll_background(self);
        self.write_new_log_lines();
        if self.log.len() > MAX_LOG_LINES {
            let dropped = self.log.len() - MAX_LOG_LINES;
            self.log.drain(..dropped);
            self.log_written = self.log_written.saturating_sub(dropped);
        }
        S::tick(self, now_seconds, ctx);
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(GAME_POLL_SECONDS));
    }

    fn log_config_home(&mut self) {
        let Some(home) = process_config_home() else {
            return;
        };
        match home.role {
            ConfigRole::Second => self.log.push(format!(
                "another launcher is already running on this PC: this one keeps its settings in {}{}",
                home.dir.display(),
                if home.seeded_from_main {
                    " (copied from the first launcher's file)"
                } else {
                    ""
                }
            )),
            ConfigRole::Override => self.log.push(format!(
                "settings folder set by the environment: {}",
                home.dir.display()
            )),
            ConfigRole::First => {}
        }
    }

    pub fn can_switch_game(&self) -> bool {
        !self.busy() && self.session.game_switch_allowed()
    }

    pub fn open_game(&mut self, profile: &'static GameProfile) {
        if !self.select_game(profile) {
            return;
        }
        self.screen = Screen::Game;
        self.refresh();
    }

    /// Makes `profile` the launcher's game without leaving the page, when a switch is allowed now.
    pub fn choose_game(&mut self, profile: &'static GameProfile) -> bool {
        if !self.select_game(profile) {
            return false;
        }
        self.refresh();
        true
    }

    pub fn install_mod_from_home(&mut self, profile: &'static GameProfile, ctx: &Context) {
        if self.busy() || !self.select_game(profile) {
            return;
        }
        self.refresh();
        self.start_install(ctx);
    }

    fn select_game(&mut self, profile: &'static GameProfile) -> bool {
        if profile.game_id == self.profile.game_id {
            return true;
        }
        if !self.can_switch_game() {
            return false;
        }
        self.profile = profile;
        self.override_text = self
            .config
            .game_dir_for(profile)
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        true
    }

    pub fn go_home(&mut self) {
        self.screen = Screen::Home;
        self.refresh();
    }

    pub fn busy(&self) -> bool {
        self.work.is_some()
    }

    pub fn start_install(&mut self, ctx: &Context) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let source = self.dll_source.clone();
        self.log.push("installing...".to_owned());
        self.work = Some(Task::spawn(move || run_install(game, source), ctx.clone()));
    }

    pub fn start_uninstall(&mut self, ctx: &Context) {
        let Some(game) = self.game.clone() else {
            return;
        };
        self.log.push("uninstalling...".to_owned());
        self.work = Some(Task::spawn(move || run_uninstall(game), ctx.clone()));
    }

    pub fn export_logs(&mut self) {
        let Some(dir) = data_dir().map(|dir| dir.join(LOGS_FOLDER_NAME)) else {
            self.export_note = Some("no data folder on this system".to_owned());
            return;
        };
        let path = dir.join(format!("{}.txt", format_stamp(&chrono::Local::now())));
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&path, self.log.join("\n") + "\n"));
        self.export_note = Some(match written {
            Ok(()) => format!("saved {}", path.display()),
            Err(error) => format!("could not save the logs: {error}"),
        });
    }

    pub fn open_logs_folder(&mut self) {
        let Some(dir) = logs_dir() else {
            self.export_note = Some("no data folder on this system".to_owned());
            return;
        };
        let opened =
            std::fs::create_dir_all(&dir).and_then(|()| open_url(&dir.display().to_string()));
        if let Err(error) = opened {
            self.export_note = Some(format!("could not open the logs folder: {error}"));
        }
    }

    pub(super) fn write_new_log_lines(&mut self) {
        let Some(writer) = self.log_writer.as_mut() else {
            return;
        };
        for line in self.log.iter().skip(self.log_written) {
            let _ = writer.write_line(line);
        }
        self.log_written = self.log.len();
    }

    pub fn apply_override(&mut self) {
        let text = self.override_text.trim();
        let dir = (!text.is_empty()).then(|| PathBuf::from(text));
        self.config.set_game_dir_for(self.profile, dir);
        self.save_config();
        self.refresh();
    }

    pub fn find_game(&mut self) {
        self.override_text.clear();
        self.apply_override();
        match &self.game {
            Some(game) => {
                self.override_text = game.game_dir.display().to_string();
                self.log.push("found the game".to_owned());
            }
            None => self
                .log
                .push("could not find the game: type the folder".to_owned()),
        }
    }

    pub(super) fn save_config(&mut self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Err(error) = self.config.save(&path) {
            self.log.push(format!("could not save settings: {error}"));
        }
    }
}
