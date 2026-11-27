use eframe::egui::Context;

use nt_launcher_core::{
    Character, ScaleUpInputs, SeatNameChoice, SeatNameInputs, current_map, current_mode,
    declined_scale_up_kept, followed_lobby_kind, hosting_kind, own_seat_name, scale_up_offered,
};

use replicant_proto::{GUEST_BODY, GameReadiness, HOST_BODY, PartnerBody};

use crate::app::NierLauncher;
use crate::app::event_log_line;
use crate::app::{STEAM_RUN_URL_PREFIX, run_install};
use crate::config::data_dir;
use crate::game_link::{
    StartSetting, clear_boot, clear_link, write_boot, write_character, write_coop_save_file,
    write_dev_switches, write_link, write_log, write_new_game, write_settings, write_start,
};
use crate::install::{
    GAME_NEVER_APPEARED_SECONDS, GameWatch, GameWatchStep, ModStatus, end_processes, game_pids,
    mod_mismatch, open_url,
};
use crate::lobby::{
    FollowNotice, GUEST_WAIT_FOR_HOST_GAME_SECONDS, GuestWaitStep, GuestWaiting, HostClosedInputs,
    LastLaunch, LaunchMode, NameError, PlayerStatus, QuitFallback, QuitStep, ReadyInputs,
    character_id_at, character_index_of, guest_accepts_start, host_game_closed, launch_start,
    lobby_picks_character_id, lobby_ready, new_game_slot, own_character_id, own_choices,
    own_close_notice, partner_character_id, player_status, relaunch_choice, resolve_mode,
    validate_name,
};
use crate::logs::{
    LogWriter, game_log_name, launcher_log_name, logs_dir, path_as_the_game_sees_it, rotate_log,
};
use crate::net::{
    ConnectionState, DEFAULT_PLAYER_NAME, LOBBY_MODE_CONTINUE, LauncherEvent, LauncherNet,
    LobbyReady, MemberChange, PlayerSettings,
};
use crate::saves::{
    SlotError, SlotSummary, backup_coop_file, backup_root, backup_saves, coop_backup_root,
    coop_copy_target_slot, coop_gamedata_path, copy_slot_into_coop, default_slot,
    drop_lost_campaigns, format_stamp, fresh_coop_file, gamedata_path, list_backups,
    read_coop_slots, read_slots, restore_coop_backup, save_dir, seat_backups_dir, slot_label,
    slot_player_name,
};
use crate::seat_round::{GuestSeatRound, HostSeatRound, HostStartStep};
use crate::second_copy::{
    EARLY_EXIT_SECONDS, build_command, character_environment, start_environment, start_second_copy,
};
use crate::update::BUILD_COMMIT;
use nt_launcher_core::StartGateStep;
use replicant_proto::CampaignCard;

const HOST_MEMBER_SLOT: u8 = 0;
const GAME_NOT_FOUND_TEXT: &str = "Game not found. Set the folder in Settings.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Host,
    Guest,
}

impl Role {
    pub fn text(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Guest => "guest",
        }
    }
}

struct ResolvedLaunch {
    name: String,
    boot_slot: Option<u8>,
    new_game: Option<(u8, String)>,
    coop_save_file: Option<String>,
}

impl NierLauncher {
    /// Picks the kind of game HOST opens the lobby on, for the game chosen now.
    pub fn take_hosting_kind(&mut self) -> u8 {
        let has_coop_save =
            self.profile.support.saves && self.session.slots.iter().any(|slot| slot.used);
        self.session.lobby_mode = hosting_kind(has_coop_save);
        self.session.lobby_mode
    }

    /// The two checks hosting makes before it asks for a session: the game's folder, and the mod's files.
    pub fn hosting_checks(&self) -> (Result<(), String>, Result<(), String>) {
        let folder = if self.game.is_some() {
            Ok(())
        } else {
            Err(GAME_NOT_FOUND_TEXT.to_owned())
        };
        let mod_files = if self.mod_status == ModStatus::Current || self.dll_source.is_some() {
            Ok(())
        } else {
            Err(self.missing_hook_text())
        };
        (folder, mod_files)
    }

    fn missing_hook_text(&self) -> String {
        format!(
            "No {} next to the launcher to install.",
            self.profile.hook_dll_name
        )
    }

    pub fn refresh_saves(&mut self) {
        self.session.backups = coop_backup_root()
            .map(|root| list_backups(&root))
            .unwrap_or_default();
        self.session.normal_slots = self
            .game
            .as_ref()
            .and_then(save_dir)
            .and_then(|dir| read_slots(&dir).ok())
            .unwrap_or_default();
        if !self.session.copy_from_slot.is_some_and(|picked| {
            self.session
                .normal_slots
                .iter()
                .any(|slot| slot.index == picked && slot.used)
        }) {
            self.session.copy_from_slot = default_slot(&self.session.normal_slots);
        }
        self.session.slots = match self
            .game
            .as_ref()
            .and_then(save_dir)
            .map(|dir| read_coop_slots(&dir))
        {
            Some(Ok(slots)) => slots,
            Some(Err(SlotError::Io(error))) if error.kind() == std::io::ErrorKind::NotFound => {
                Vec::new()
            }
            Some(Err(error)) => {
                self.log
                    .push(format!("could not read the save slots: {error}"));
                Vec::new()
            }
            None => Vec::new(),
        };
        self.set_aside_lost_campaigns();
        self.ensure_seat_rounds();
        let still_valid = self.session.selected_slot.is_some_and(|picked| {
            self.session
                .slots
                .iter()
                .any(|slot| slot.index == picked && slot.used)
        });
        if !still_valid {
            self.session.selected_slot = default_slot(&self.session.slots);
        }
    }

    pub fn own_character_id(&self, is_guest: bool) -> &'static str {
        own_character_id(
            self.profile,
            self.session.link.rules,
            is_guest,
            self.wanted_character_id(),
        )
    }

    pub fn partner_character_id(&self, is_guest: bool) -> Option<&'static str> {
        partner_character_id(
            self.profile,
            self.session.link.rules,
            is_guest,
            self.peer_character_id(),
        )
    }

    pub fn own_character_index(&self, is_guest: bool) -> Option<u8> {
        character_index_of(self.profile, self.own_character_id(is_guest))
    }

    pub fn own_character_choices(&self) -> Vec<&'static Character> {
        own_choices(self.profile, self.session.link.rules)
    }

    pub fn set_start(&mut self, start: StartSetting) {
        if self.config.game.start != start {
            self.config.game.start = start;
            self.save_config();
        }
    }

    fn wanted_character_id(&self) -> Option<&str> {
        self.config
            .game
            .character_ids
            .get(self.profile.game_id)
            .map(String::as_str)
    }

    fn peer_character_id(&self) -> Option<&'static str> {
        self.session
            .link
            .partner_character()
            .and_then(|index| character_id_at(self.profile, index))
    }

    pub fn set_character_id(&mut self, id: &str) {
        if self.config.game.set_character_id(self.profile.game_id, id) {
            self.log.push(format!("lobby: you picked character {id}"));
            self.save_config();
        }
    }

    pub fn player_name(&self) -> String {
        self.config
            .game
            .player_name
            .clone()
            .unwrap_or_else(|| DEFAULT_PLAYER_NAME.to_owned())
    }

    pub fn effective_player_name(&self) -> String {
        self.own_seat_name().name
    }

    /// The co-op save picked to continue, when one is.
    pub fn selected_save(&self) -> Option<&SlotSummary> {
        let picked = self.session.selected_slot?;
        self.session
            .slots
            .iter()
            .find(|slot| slot.index == picked && slot.used)
    }

    /// The name on the own seat, the one the session and the game get, and whether it may be typed into.
    pub fn own_seat_name(&self) -> SeatNameChoice {
        let typed = validate_name(&self.session.new_game_name).ok();
        let picked = slot_player_name(&self.session.slots, self.session.selected_slot);
        let stored = self.player_name();
        let card_seat_name = self
            .campaign_card()
            .and_then(|card| card.second_seat.as_ref())
            .map(|seat| seat.summary.name.as_str());
        own_seat_name(SeatNameInputs {
            mode: self.session.lobby_mode,
            viewer_is_guest: self.session.link.guest,
            partner_seated: !self.session.link.members.is_empty(),
            picked_save_name: picked.as_deref(),
            hosts_card_seat_name: card_seat_name,
            typed_name: typed.as_deref(),
            stored_name: &stored,
        })
    }

    pub fn name_check(&self) -> Result<String, NameError> {
        validate_name(&self.session.new_game_name)
    }

    pub fn lobby_ready_as(&self, is_guest: bool) -> LobbyReady {
        lobby_ready(ReadyInputs {
            mode: self.session.lobby_mode,
            game_ok: self.can_start_game(),
            name_ok: self.name_check().is_ok(),
            new_game_slot_free: new_game_slot(&self.session.slots).is_some(),
            continue_slot: if is_guest && self.guest_plays_a_seat() {
                Some(0)
            } else {
                self.continue_slot()
            },
            is_guest,
        })
    }

    pub fn own_lobby_body(&self) -> PartnerBody {
        if self.session.link.guest {
            GUEST_BODY
        } else {
            HOST_BODY
        }
    }

    pub fn own_lobby_ready(&self) -> LobbyReady {
        self.lobby_ready_as(self.session.link.guest)
    }

    pub fn note_events(&mut self, events: &[LauncherEvent], net: &dyn LauncherNet) {
        let game_name = self.profile.display_name;
        // A session's end is logged by the page, once it knows where the launcher went.
        self.log.extend(
            events
                .iter()
                .filter(|event| !matches!(event, LauncherEvent::SessionEnded { .. }))
                .map(|event| event_log_line(event, game_name)),
        );
        for event in events {
            self.feed_seat_rounds(event, net);
            match event {
                LauncherEvent::GameChangedSettings { settings } => {
                    self.config.game.take_player_settings(*settings);
                    self.apply_settings();
                }
                LauncherEvent::SessionOptionsChanged { options } if self.session.link.guest => {
                    self.session.host_options_seen = Some(*options);
                }
                LauncherEvent::SessionOptionsChanged { options } => {
                    self.config.game.take_session_options(*options);
                    self.apply_settings();
                }
                LauncherEvent::OwnGameReadiness { readiness } => {
                    self.session.own_readiness = *readiness
                }
                LauncherEvent::MemberChanged {
                    change: MemberChange::Readiness(readiness),
                    ..
                } => {
                    self.session.partner_game_seen_linked |= *readiness != GameReadiness::NotLinked;
                }
                LauncherEvent::GameLinked => self.session.game_linked_since_launch = true,
                LauncherEvent::GameUnlinked { .. }
                    if self.session.game_linked_since_launch && self.session.lobby_started =>
                {
                    self.mark_game_closed();
                }
                LauncherEvent::LobbyStartReceived { .. } => self.start_as_guest(),
                LauncherEvent::SessionEnded { cause, last_seen } => {
                    self.session.session_ends.push((*cause, last_seen.clone()));
                    self.session.lobby_started = false;
                    self.session.guest_waiting = None;
                    self.session.partner_game_seen_linked = false;
                    self.session.follow_notice = None;
                    self.session.quit_fallback = None;
                }
                LauncherEvent::MemberLeft { .. }
                | LauncherEvent::Stopped
                | LauncherEvent::Failed { .. } => {
                    self.session.lobby_started = false;
                    self.session.guest_waiting = None;
                    self.session.partner_game_seen_linked = false;
                    self.session.follow_notice = None;
                    self.session.quit_fallback = None;
                }
                _ => {}
            }
        }
    }

    pub fn release_game_link(&mut self) {
        if let Some(copy) = self.session.second_copy.take() {
            copy.kill_tree();
        }
        if let Some(game) = &self.game
            && let Err(error) = clear_link(game.profile, &game.game_dir)
                .and_then(|()| clear_boot(game.profile, &game.game_dir))
        {
            self.log
                .push(format!("could not clean up the link: {error}"));
        }
    }

    pub fn can_start_game(&self) -> bool {
        self.game.is_some()
            && self.profile.support.start
            && (!self.any_game_running || crate::DEV_BUILD)
            && !self.busy()
            && (self.mod_status == ModStatus::Current || self.dll_source.is_some())
    }

    fn start_as_guest(&mut self) {
        let own = self.own_lobby_ready();
        let connected = self.session.link.state == ConnectionState::Connected;
        if !guest_accepts_start(
            connected,
            self.session.link.guest,
            self.session.lobby_started,
            own,
        ) {
            self.log.push(
                "ignored a start from the host: not connected, not ready or already started"
                    .to_owned(),
            );
            return;
        }
        self.begin_game_launch();
        self.session.lobby_started = true;
        self.session.guest_waiting = Some(GuestWaiting::new(own.mode));
        self.log
            .push("waiting for the host's game to start".to_owned());
    }

    fn begin_game_launch(&mut self) {
        self.session.game_closed = false;
        self.session.follow_notice = None;
        self.session.game_linked_since_launch = false;
        self.session.partner_game_seen_linked =
            self.session.link.partner_readiness() != GameReadiness::NotLinked;
    }

    pub(super) fn step_guest_wait(&mut self, now_seconds: f64) {
        let Some(waiting) = self.session.guest_waiting.as_mut() else {
            return;
        };
        let mode = waiting.mode;
        match waiting.step(self.session.link.partner_readiness(), now_seconds) {
            GuestWaitStep::KeepWaiting => {}
            GuestWaitStep::LaunchNow => {
                self.session.guest_waiting = None;
                self.session.lobby_started = false;
                self.launch(Role::Guest, mode);
            }
            GuestWaitStep::GiveUp => {
                self.session.guest_waiting = None;
                self.session.lobby_started = false;
                self.fail_launch(format!(
                    "the host's game did not start within {GUEST_WAIT_FOR_HOST_GAME_SECONDS:.0} s"
                ));
            }
        }
    }

    pub(super) fn poll_game_process(&mut self, now_seconds: f64, ctx: &Context) {
        let pids = game_pids(self.profile);
        self.any_game_running = !pids.is_empty();
        self.session.own_game_running = self
            .session
            .game_watch
            .as_ref()
            .is_some_and(|watch| !watch.pids_running(&pids).is_empty());
        let Some(watch) = self.session.game_watch.as_mut() else {
            return;
        };
        match watch.step(&pids, now_seconds) {
            GameWatchStep::Waiting | GameWatchStep::Running => {}
            GameWatchStep::Exited => {
                self.session.game_watch = None;
                self.log.push("the game closed".to_owned());
                self.mark_game_closed();
                self.upload_after_game(ctx);
            }
            GameWatchStep::NeverAppeared => {
                self.session.game_watch = None;
                self.fail_launch(format!(
                    "the game did not start within {GAME_NEVER_APPEARED_SECONDS:.0} s"
                ));
                self.mark_game_closed();
            }
        }
    }

    fn mark_game_closed(&mut self) {
        let session_up = self.session.link.state == ConnectionState::Connected;
        let host_close_in_progress = self.session.quit_fallback.take().is_some()
            || self.session.follow_notice == Some(FollowNotice::HostGameClosed);
        let already_closed = self.session.game_closed;
        self.session.game_watch = None;
        self.session.own_game_running = false;
        self.session.seat_flush_due |= self.session.link.guest;
        self.session.game_closed = true;
        self.session.lobby_started = false;
        self.session.own_readiness = GameReadiness::NotLinked;
        if already_closed {
            return;
        }
        self.session.follow_notice = own_close_notice(session_up, host_close_in_progress);
        match self.session.follow_notice {
            Some(FollowNotice::HostGameClosed) => {
                self.log
                    .push("follow: this game is closed, as the host's game closed".to_owned());
            }
            Some(FollowNotice::YourGameClosed) if self.session.link.guest => self.log.push(
                "follow: your game closed during a session, relaunch and rejoin is offered"
                    .to_owned(),
            ),
            Some(FollowNotice::YourGameClosed) => self.log.push(
                "follow: your game closed during a session, the guest's game will be closed"
                    .to_owned(),
            ),
            None => {}
        }
    }

    pub fn take_quit_request(&mut self) -> bool {
        std::mem::take(&mut self.session.quit_request_pending)
    }

    pub(super) fn step_follow_host_game(&mut self, now_seconds: f64) {
        let host_closed = host_game_closed(HostClosedInputs {
            guest: self.session.link.guest,
            session_up: self.session.link.state == ConnectionState::Connected,
            lobby_started: self.session.lobby_started,
            waiting_for_host_game: self.session.guest_waiting.is_some(),
            own_game_closed: self.session.game_closed,
            partner_seen_linked: self.session.partner_game_seen_linked,
            partner: self.session.link.partner_readiness(),
            notice_shown: self.session.follow_notice.is_some(),
        });
        if host_closed {
            self.log
                .push("follow: the host's game closed, asking this game to quit".to_owned());
            self.session.follow_notice = Some(FollowNotice::HostGameClosed);
            self.session.quit_request_pending = true;
            self.session.quit_fallback = Some(QuitFallback::new(now_seconds));
        }
        let Some(fallback) = self.session.quit_fallback.as_mut() else {
            return;
        };
        if fallback.step(now_seconds) != QuitStep::EndProcesses {
            return;
        }
        let pids = self
            .session
            .game_watch
            .as_ref()
            .map(|watch| watch.pids_running(&game_pids(self.profile)))
            .unwrap_or_default();
        if let Some(copy) = &self.session.second_copy {
            self.log
                .push("follow: the game did not quit in time, ending the second copy".to_owned());
            copy.force_kill_tree();
        }
        if pids.is_empty() {
            if self.session.second_copy.is_none() {
                self.log.push(
                    "follow: the game did not quit in time and no watched process is left to end"
                        .to_owned(),
                );
            }
            return;
        }
        self.log.push(format!(
            "follow: the game did not quit in time, ending process {pids:?}"
        ));
        end_processes(&pids);
    }

    pub fn can_relaunch_and_rejoin(&self) -> bool {
        self.session.link.guest
            && self.session.follow_notice == Some(FollowNotice::YourGameClosed)
            && self.session.last_launch.is_some()
            && self.session.link.state == ConnectionState::Connected
    }

    pub fn relaunch_and_rejoin(&mut self) {
        let Some(last) = self
            .session
            .last_launch
            .filter(|_| self.can_relaunch_and_rejoin())
        else {
            return;
        };
        let (mode, slot) = relaunch_choice(last, |slot| {
            self.session
                .slots
                .iter()
                .any(|summary| summary.index == slot && summary.used)
        });
        if let Some(slot) = slot {
            self.session.selected_slot = Some(slot);
        }
        self.session.lobby_mode = mode;
        self.log.push(format!(
            "follow: relaunching your game (mode {mode}, slot {}), waiting for the host's game",
            slot.map_or_else(|| "none".to_owned(), slot_label)
        ));
        self.begin_game_launch();
        self.session.lobby_started = true;
        self.session.guest_waiting = Some(GuestWaiting::new(mode));
    }

    fn remember_launch(&mut self, role: Role, mode: u8, resolved: &ResolvedLaunch) {
        let slot = resolved
            .boot_slot
            .or(resolved.new_game.as_ref().map(|(slot, _)| *slot));
        self.session.last_launch = Some(LastLaunch {
            guest: role == Role::Guest,
            mode,
            slot,
        });
    }

    pub fn your_player_status(&self) -> PlayerStatus {
        player_status(
            self.own_lobby_ready().ready,
            self.session.own_readiness,
            self.session.game_closed,
        )
    }

    pub fn their_player_status(&self) -> PlayerStatus {
        let partner = self.session.link.partner();
        let ready = partner
            .and_then(|partner| partner.lobby)
            .is_some_and(|lobby| lobby.ready);
        let readiness = self.session.link.partner_readiness();
        let closed = self.session.partner_game_seen_linked && readiness == GameReadiness::NotLinked;
        player_status(ready, readiness, closed)
    }

    pub fn launch(&mut self, role: Role, mode: u8) -> bool {
        self.switch_launcher_log(role);
        self.note_run_started(role);
        self.refresh();
        if role == Role::Host {
            self.begin_game_launch();
        }
        if role == Role::Guest
            && mode == LOBBY_MODE_CONTINUE
            && self.guest_plays_a_seat()
            && self.seat_launch().is_none()
        {
            self.fail_launch(
                "The host's save for your seat was not written on this machine (see the log), so the game was not started."
                    .to_owned(),
            );
            return false;
        }
        let Some(resolved) = self.resolve_launch(mode) else {
            self.fail_launch(
                "could not start: no valid name or save slot for this mode".to_owned(),
            );
            return false;
        };
        self.session.lobby_started = true;
        if self.any_game_running {
            self.launch_second_copy(role, &resolved);
            if self.session.lobby_started {
                self.remember_launch(role, mode, &resolved);
            }
            return self.session.lobby_started;
        }
        if self.mod_status != ModStatus::Current
            && let Some(game) = self.game.clone()
        {
            let report = run_install(game, self.dll_source.clone());
            let failed = report.failed;
            self.log.extend(report.lines);
            self.refresh();
            if failed {
                self.session.lobby_started = false;
                return false;
            }
        }
        let log_path = self.start_game_log(role);
        if let (Some(game), Some(port)) = (&self.game, self.session.link_port) {
            if let Err(error) = write_link(game.profile, &game.game_dir, port, &resolved.name) {
                self.log
                    .push(format!("could not write the link for the game: {error}"));
            }
            if let Some(log_path) = &log_path
                && let Err(error) = write_log(game.profile, &game.game_dir, log_path)
            {
                self.log
                    .push(format!("could not write the game log path: {error}"));
            }
            if lobby_picks_character_id(game.profile) {
                self.write_character_file(role);
            } else {
                self.write_boot_settings(&resolved);
            }
            self.write_settings_file();
        }
        let pids_before_launch = game_pids(self.profile);
        match open_url(&format!(
            "{STEAM_RUN_URL_PREFIX}{}",
            self.profile.steam_app_id
        )) {
            Ok(()) => {
                self.log.push("asked Steam to start the game".to_owned());
                self.remember_launch(role, mode, &resolved);
                self.session.game_watch = Some(GameWatch::new(&pids_before_launch));
            }
            Err(error) => {
                self.log.push(format!("could not open Steam: {error}"));
                self.session.lobby_started = false;
                return false;
            }
        }
        true
    }

    fn write_character_file(&mut self, role: Role) {
        let Some(game) = &self.game else {
            return;
        };
        let is_guest = role == Role::Guest;
        let character_id = self.own_character_id(is_guest);
        let partner_id = self.partner_character_id(is_guest);
        self.log.push(format!(
            "{}: playing as {character_id}, the other player as {} ({}), start {:?}",
            game.profile.display_name,
            partner_id.unwrap_or("not known yet"),
            role.text(),
            self.launch_start()
        ));
        if let Err(error) = write_character(
            game.profile,
            &game.game_dir,
            role.text(),
            character_id,
            partner_id,
        ) {
            self.log
                .push(format!("could not write the character: {error}"));
        }
        if let Err(error) = write_start(game.profile, &game.game_dir, self.launch_start()) {
            self.log
                .push(format!("could not write the start point: {error}"));
        }
    }

    fn write_boot_settings(&mut self, resolved: &ResolvedLaunch) {
        let Some(game) = &self.game else {
            return;
        };
        let block_saves = false;
        let coop_file = save_dir(game).and_then(|saves| coop_gamedata_path(&saves));
        self.log.push(match coop_file {
            Some(path) => format!(
                "co-op save file: {} ({})",
                path.display(),
                std::fs::metadata(&path).map_or_else(
                    |error| format!("missing: {error}"),
                    |meta| format!("{} bytes", meta.len())
                )
            ),
            None => "co-op save file: no save folder found".to_owned(),
        });
        let written = match &resolved.new_game {
            Some((slot, name)) => {
                write_new_game(game.profile, &game.game_dir, *slot, name, block_saves)
            }
            None => write_boot(
                game.profile,
                &game.game_dir,
                resolved.boot_slot,
                block_saves,
            ),
        }
        .and_then(|()| {
            write_coop_save_file(
                game.profile,
                &game.game_dir,
                resolved.coop_save_file.as_deref(),
            )
        });
        if let Err(error) = written {
            self.log
                .push(format!("could not write the boot settings: {error}"));
        }
    }

    fn plan_launch(&self, mode: u8) -> Option<ResolvedLaunch> {
        if mode == LOBBY_MODE_CONTINUE && self.session.link.guest && self.guest_plays_a_seat() {
            return self.seat_launch();
        }
        let new_game_name = self.name_check().ok();
        let plan = resolve_mode(mode, self.continue_slot(), new_game_name)?;
        match plan {
            LaunchMode::Continue { slot } => Some(ResolvedLaunch {
                name: slot_player_name(&self.session.slots, Some(slot))
                    .unwrap_or_else(|| self.effective_player_name()),
                boot_slot: Some(slot),
                new_game: None,
                coop_save_file: None,
            }),
            LaunchMode::NewGame { name } => Some(ResolvedLaunch {
                boot_slot: None,
                new_game: Some((new_game_slot(&self.session.slots)?, name.clone())),
                name,
                coop_save_file: None,
            }),
        }
    }

    fn continue_slot(&self) -> Option<u8> {
        // The hook of such a game picks the newest co-op save itself, so the slot is only a token.
        self.session.selected_slot.or(self
            .profile
            .support
            .hook_runs_the_campaign_start
            .then_some(0))
    }

    pub fn launch_start(&self) -> StartSetting {
        launch_start(
            self.config.game.start,
            self.profile.support.hook_runs_the_campaign_start,
            self.session.lobby_mode,
            current_mode(self.profile, self.session.link.rules)
                .is_none_or(|mode| mode.is_campaign()),
            current_map(self.profile, self.session.link.rules).map(|map| map.start_index),
        )
    }

    fn resolve_launch(&mut self, mode: u8) -> Option<ResolvedLaunch> {
        let new_game = self.plan_launch(mode)?.new_game.is_some();
        if new_game {
            if !self.any_game_running {
                self.ensure_coop_file();
            }
            self.refresh_saves();
        }
        let resolved = self.plan_launch(mode)?;
        if let Some((slot, name)) = &resolved.new_game {
            self.log.push(format!(
                "starting a new co-op game in slot {} as {name}",
                slot_label(*slot)
            ));
            self.config.game.player_name = Some(name.clone());
            self.save_config();
        }
        Some(resolved)
    }

    fn ensure_coop_file(&mut self) {
        let Some(saves) = self.game.as_ref().and_then(save_dir) else {
            return;
        };
        let Some(target) = coop_gamedata_path(&saves) else {
            return;
        };
        if target.is_file() {
            return;
        }
        let vanilla = gamedata_path(&saves).and_then(|path| std::fs::read(path).ok());
        match fresh_coop_file(vanilla.as_deref()) {
            Ok(bytes) => match std::fs::write(&target, bytes) {
                Ok(()) => self.log.push("made a fresh co-op save file".to_owned()),
                Err(error) => self
                    .log
                    .push(format!("could not write the co-op save file: {error}")),
            },
            Err(SlotError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                self.log
                    .push("no normal save file yet: the game makes the co-op save".to_owned());
            }
            Err(error) => self
                .log
                .push(format!("could not make a fresh co-op save file: {error}")),
        }
    }

    fn fail_launch(&mut self, message: String) {
        self.log.push(message);
    }

    pub fn player_settings(&self) -> PlayerSettings {
        self.config.game.player_settings(crate::DEV_BUILD)
    }

    pub fn apply_settings(&mut self) {
        self.save_config();
        self.write_settings_file();
    }

    fn write_settings_file(&mut self) {
        let Some(game) = &self.game else {
            return;
        };
        if let Err(error) = write_settings(
            game.profile,
            &game.game_dir,
            &self.player_settings(),
            &self.config.game.session_options(),
        ) {
            self.log
                .push(format!("could not write the game settings: {error}"));
        }
        if let Err(error) = write_dev_switches(game.profile, &game.game_dir, crate::DEV_BUILD) {
            self.log
                .push(format!("could not write the dev switches: {error}"));
        }
    }

    fn launch_second_copy(&mut self, role: Role, resolved: &ResolvedLaunch) {
        if !crate::DEV_BUILD {
            self.log.push("the game is already running".to_owned());
            self.session.lobby_started = false;
            return;
        }
        let (Some(game), Some(port)) = (self.game.clone(), self.session.link_port) else {
            self.fail_second_copy("no game or no link port for a second copy".to_owned());
            return;
        };
        if let Some(message) =
            mod_mismatch(game.profile, &game.game_dir, self.dll_source.as_deref())
        {
            self.fail_second_copy(message);
            return;
        }
        if !lobby_picks_character_id(game.profile) {
            self.write_boot_settings(resolved);
        }
        self.write_settings_file();
        let log_path = self.start_game_log(role);
        let command = match build_command(
            &game,
            port,
            &resolved.name,
            resolved.boot_slot,
            resolved
                .new_game
                .as_ref()
                .map(|(slot, name)| (*slot, name.as_str())),
            log_path.as_deref(),
        ) {
            Ok(mut command) => {
                if lobby_picks_character_id(game.profile) {
                    command.envs.extend(character_environment(
                        role.text(),
                        self.own_character_id(role == Role::Guest),
                        self.partner_character_id(role == Role::Guest),
                    ));
                    command.envs.extend(start_environment(self.launch_start()));
                }
                command
            }
            Err(error) => {
                self.fail_second_copy(format!("could not start a second copy: {error}"));
                return;
            }
        };
        match start_second_copy(&command) {
            Ok(copy) => {
                self.log.push(format!(
                    "started a second game copy as the {}",
                    if role == Role::Host { "host" } else { "guest" }
                ));
                self.session.second_copy = Some(copy);
            }
            Err(error) => self.fail_second_copy(format!("could not start a second copy: {error}")),
        }
    }

    pub fn copy_launch_command(&mut self, ctx: &Context) {
        let (Some(game), Some(port)) = (self.game.clone(), self.session.link_port) else {
            self.log
                .push("no game or no link port to build the command".to_owned());
            return;
        };
        let Some(resolved) = self.plan_launch(self.session.lobby_mode) else {
            self.log
                .push("no valid name or save slot to build the command".to_owned());
            return;
        };
        match build_command(
            &game,
            port,
            &resolved.name,
            resolved.boot_slot,
            resolved
                .new_game
                .as_ref()
                .map(|(slot, name)| (*slot, name.as_str())),
            None,
        ) {
            Ok(command) => {
                ctx.copy_text(command.shell_line());
                self.log.push(format!(
                    "copied the launch command: {}",
                    command.shell_line()
                ));
            }
            Err(error) => self
                .log
                .push(format!("could not build the launch command: {error}")),
        }
    }

    fn switch_launcher_log(&mut self, role: Role) {
        if self.session.role_log_chosen {
            return;
        }
        self.session.role_log_chosen = true;
        self.write_new_log_lines();
        let Some(dir) = logs_dir() else {
            return;
        };
        self.log_writer = LogWriter::start(&dir, launcher_log_name(role), BUILD_COMMIT).ok();
        self.log_written = 0;
        self.write_new_log_lines();
    }

    fn start_game_log(&mut self, role: Role) -> Option<String> {
        let path = logs_dir()?.join(game_log_name(role));
        if let Err(error) = std::fs::create_dir_all(path.parent()?).and_then(|()| rotate_log(&path))
        {
            self.log
                .push(format!("could not rotate the game log: {error}"));
        }
        Some(path_as_the_game_sees_it(&path))
    }

    fn fail_second_copy(&mut self, message: String) {
        self.session.lobby_started = false;
        self.log.push(message);
    }

    pub(super) fn poll_second_copy(&mut self) {
        let Some(copy) = &self.session.second_copy else {
            return;
        };
        let output = copy.take_output();
        self.log.extend(
            output
                .lines
                .into_iter()
                .map(|line| format!("[copy] {line}")),
        );
        let Some(exit) = output.exit else {
            return;
        };
        self.session.second_copy = None;
        self.mark_game_closed();
        if exit.seconds < EARLY_EXIT_SECONDS {
            self.log.push(format!(
                "the second copy closed after {:.0} s (exit {}); see second-copy.log",
                exit.seconds,
                exit.code
                    .map_or_else(|| "none".to_owned(), |code| code.to_string())
            ));
        }
    }

    pub fn backup_saves(&mut self) {
        let (Some(game), Some(root)) = (&self.game, backup_root()) else {
            self.log
                .push("no game found, so no saves to back up".to_owned());
            return;
        };
        let Some(saves) = save_dir(game) else {
            self.log
                .push("could not find the Documents folder".to_owned());
            return;
        };
        let stamp = format_stamp(&chrono::Local::now());
        match backup_saves(&saves, &root, &stamp) {
            Ok((_, files)) => self
                .log
                .push(format!("saved backup {stamp} ({files} files)")),
            Err(error) => self.log.push(format!("backup failed: {error}")),
        }
        self.refresh_saves();
    }

    pub fn backup_coop_saves(&mut self) {
        let (Some(game), Some(root)) = (&self.game, coop_backup_root()) else {
            self.log
                .push("no game found, so no co-op saves to back up".to_owned());
            return;
        };
        let Some(saves) = save_dir(game) else {
            self.log
                .push("could not find the Documents folder".to_owned());
            return;
        };
        let stamp = format_stamp(&chrono::Local::now());
        match backup_coop_file(&saves, &root, &stamp) {
            Ok(_) => self.log.push(format!("saved co-op backup {stamp}")),
            Err(error) => self.log.push(format!("co-op backup failed: {error}")),
        }
        self.refresh_saves();
    }

    pub fn restore_selected_backup(&mut self) {
        let (Some(game), Some(root), Some(stamp)) = (
            &self.game,
            coop_backup_root(),
            self.session.selected_backup.clone(),
        ) else {
            return;
        };
        if self.any_game_running {
            self.log
                .push("close the game before restoring saves".to_owned());
            return;
        }
        let Some(saves) = save_dir(game) else {
            self.log
                .push("could not find the Documents folder".to_owned());
            return;
        };
        let now = format_stamp(&chrono::Local::now());
        match restore_coop_backup(&saves, &root, &stamp, &now) {
            Ok(_) => self.log.push(format!(
                "restored co-op backup {stamp}; the co-op saves it replaced are in before-restore-{now}"
            )),
            Err(error) => self.log.push(format!("restore failed: {error}")),
        }
        self.refresh_saves();
    }

    pub fn copy_normal_slot_into_coop(&mut self) {
        let (Some(game), Some(from)) = (&self.game, self.session.copy_from_slot) else {
            return;
        };
        if self.any_game_running {
            self.log
                .push("close the game before copying a save".to_owned());
            return;
        }
        let Some(saves) = save_dir(game) else {
            self.log
                .push("could not find the Documents folder".to_owned());
            return;
        };
        let to = match coop_copy_target_slot(&saves) {
            Ok(slot) => slot,
            Err(error) => {
                self.log.push(format!("copy refused: {error}"));
                return;
            }
        };
        let stamp = format_stamp(&chrono::Local::now());
        if let Some(root) = coop_backup_root()
            && coop_gamedata_path(&saves).is_some_and(|path| path.is_file())
            && let Err(error) = backup_coop_file(&saves, &root, &format!("before-copy-{stamp}"))
        {
            self.log.push(format!(
                "copy refused: could not back up the co-op file first ({error})"
            ));
            return;
        }
        match copy_slot_into_coop(&saves, from, to) {
            Ok(_) => {
                self.log.push(format!(
                    "copied normal slot {} into co-op slot {}",
                    slot_label(from),
                    slot_label(to)
                ));
            }
            Err(error) => self.log.push(format!("copy failed: {error}")),
        }
        self.refresh_saves();
    }

    /// Once joined, a guest's lobby runs the host's kind of game (new or saved), whichever tab it joined from.
    pub fn follow_the_hosts_kind(&mut self) {
        if !self.session.link.guest || self.session.link.state != ConnectionState::Connected {
            return;
        }
        let host_kind = self
            .session
            .link
            .member(HOST_MEMBER_SLOT)
            .and_then(|host| host.lobby)
            .map(|lobby| lobby.mode);
        let kind = followed_lobby_kind(self.session.lobby_mode, true, host_kind);
        if kind == self.session.lobby_mode {
            return;
        }
        self.log.push(format!(
            "lobby: following the host's kind of game (mode {kind})"
        ));
        self.session.lobby_mode = kind;
        self.session.tab_to_follow = Some(kind);
    }

    pub fn guest_plays_a_seat(&self) -> bool {
        self.session.lobby_mode == LOBBY_MODE_CONTINUE
            && self
                .session
                .guest_round
                .as_ref()
                .is_some_and(GuestSeatRound::seat_expected)
    }

    pub fn campaign_card(&self) -> Option<&CampaignCard> {
        self.session.guest_round.as_ref()?.card()
    }

    #[cfg(feature = "snapshots")]
    pub(crate) fn hold_campaign_card(&mut self, card: CampaignCard) {
        let mut round = GuestSeatRound::new(None, Vec::new(), std::path::PathBuf::new());
        round.on_event(
            &crate::net::StubNet,
            &LauncherEvent::CampaignCardReceived { card },
        );
        self.session.guest_round = Some(round);
    }

    #[cfg(feature = "snapshots")]
    pub(crate) fn hold_card_without_seat(&mut self) {
        let Some(slot) = self.selected_save().cloned() else {
            return;
        };
        let mut round = HostSeatRound::new(std::path::PathBuf::new());
        round.hold_card_without_seat(slot);
        self.session.host_round = Some(round);
    }

    pub fn host_start_waiting(&self) -> bool {
        self.session.pending_host_start.is_some()
    }

    pub fn press_start(&mut self, net: &dyn LauncherNet, mode: u8, now_seconds: f64) {
        self.refresh_saves();
        let slot = self.session.selected_slot.and_then(|picked| {
            self.session
                .slots
                .iter()
                .find(|slot| slot.index == picked && slot.used)
                .cloned()
        });
        let guest = self.session.link.partner().map(|partner| partner.slot);
        let step = match (
            mode == LOBBY_MODE_CONTINUE,
            slot,
            guest,
            self.session.host_round.as_mut(),
        ) {
            (true, Some(slot), Some(guest), Some(round)) => {
                round.begin_start(net, guest, &slot, now_seconds)
            }
            _ => HostStartStep::LaunchNow,
        };
        self.take_round_logs();
        match step {
            HostStartStep::LaunchNow => {
                if self.launch(Role::Host, mode) {
                    net.start_lobby(mode);
                }
            }
            HostStartStep::Waiting => {
                self.session.pending_host_start = Some(mode);
            }
            HostStartStep::Stop(reason) => self.fail_launch(reason),
        }
    }

    pub fn scale_up_offered(&self) -> bool {
        let picked = self.selected_save().map(|slot| slot.index);
        scale_up_offered(ScaleUpInputs {
            viewer_is_guest: self.session.link.guest,
            continue_mode: self.session.lobby_mode == LOBBY_MODE_CONTINUE,
            already_started: self.session.lobby_started
                || self.session.pending_host_start.is_some(),
            picked_slot: picked,
            guest_connected: self.session.link.partner().is_some(),
            picked_slot_has_seat: picked.and_then(|slot| {
                self.session
                    .host_round
                    .as_ref()
                    .and_then(|round| round.picked_slot_has_seat(slot))
            }),
            declined_slot: self.session.scale_up_declined,
        })
    }

    pub fn scale_up_guest_name(&self) -> Option<String> {
        self.session
            .link
            .partner()
            .map(|partner| partner.name.trim().to_owned())
    }

    pub fn decline_scale_up(&mut self) {
        self.session.scale_up_declined = self.session.selected_slot;
    }

    pub fn scale_up_partner(&mut self, net: &dyn LauncherNet) {
        let (Some(name), Some(round)) =
            (self.scale_up_guest_name(), self.session.host_round.as_mut())
        else {
            return;
        };
        if let Err(reason) = round.give_seat_copy(net, &name) {
            self.log.push(format!(
                "could not give {name} a copy of the host's save: {reason}"
            ));
            self.session.scale_up_declined = self.session.selected_slot;
        }
        self.take_round_logs();
    }

    pub fn step_seat_round(&mut self, net: &dyn LauncherNet, now_seconds: f64) {
        if let Some(step) = self
            .session
            .host_round
            .as_mut()
            .and_then(|round| round.tick(now_seconds))
        {
            self.on_start_gate(step, net);
        }
        if std::mem::take(&mut self.session.seat_flush_due)
            && let Some(round) = self.session.guest_round.as_mut()
        {
            round.flush(net);
        }
        self.session.scale_up_declined = declined_scale_up_kept(
            self.session.scale_up_declined,
            self.session.selected_slot,
            self.session.link.partner().is_some(),
        );
        self.send_card_for_pick(net);
        self.take_round_logs();
    }

    pub fn before_leaving(&mut self, net: &dyn LauncherNet) {
        if self.session.link.guest
            && let Some(round) = self.session.guest_round.as_mut()
        {
            round.flush(net);
        }
        self.session.pending_host_start = None;
        self.take_round_logs();
    }

    fn feed_seat_rounds(&mut self, event: &LauncherEvent, net: &dyn LauncherNet) {
        let saved_on_the_host =
            !self.session.link.guest && matches!(event, LauncherEvent::GameSaved { .. });
        if !saved_on_the_host && let Some(round) = self.session.guest_round.as_mut() {
            round.on_event(net, event);
        }
        let step = if self.session.link.guest {
            None
        } else {
            self.session
                .host_round
                .as_mut()
                .and_then(|round| round.on_event(net, event))
        };
        self.take_round_logs();
        if let Some(step) = step {
            self.on_start_gate(step, net);
        }
    }

    fn on_start_gate(&mut self, step: StartGateStep, net: &dyn LauncherNet) {
        let Some(mode) = self.session.pending_host_start.take() else {
            return;
        };
        match step {
            StartGateStep::Launch => {
                if self.launch(Role::Host, mode) {
                    net.start_lobby(mode);
                }
            }
            StartGateStep::Stop(reason) => self.fail_launch(reason),
            StartGateStep::Wait => self.session.pending_host_start = Some(mode),
        }
    }

    fn send_card_for_pick(&mut self, net: &dyn LauncherNet) {
        let open = matches!(
            self.session.link.state,
            ConnectionState::Hosting | ConnectionState::Connected
        );
        if self.session.link.guest
            || !open
            || self.session.lobby_mode != LOBBY_MODE_CONTINUE
            || self.session.pending_host_start.is_some()
        {
            return;
        }
        let Some(slot) = self.session.selected_slot.and_then(|picked| {
            self.session
                .slots
                .iter()
                .find(|slot| slot.index == picked && slot.used)
                .cloned()
        }) else {
            return;
        };
        if let Some(round) = self.session.host_round.as_mut()
            && round.card_slot() != Some(slot.index)
        {
            round.pick(net, &slot);
        }
    }

    fn take_round_logs(&mut self) {
        if let Some(round) = self.session.host_round.as_mut() {
            self.log.append(&mut round.log);
        }
        if let Some(round) = self.session.guest_round.as_mut() {
            self.log.append(&mut round.log);
        }
    }

    fn seat_launch(&self) -> Option<ResolvedLaunch> {
        let file = self
            .session
            .guest_round
            .as_ref()?
            .session_file_name()?
            .to_owned();
        let name = self
            .campaign_card()
            .and_then(|card| card.second_seat.as_ref())
            .map(|seat| seat.summary.name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| self.player_name());
        Some(ResolvedLaunch {
            name,
            boot_slot: Some(0),
            new_game: None,
            coop_save_file: Some(file),
        })
    }

    fn set_aside_lost_campaigns(&mut self) {
        if self.any_game_running || self.session.slots.is_empty() {
            return;
        }
        let Some(coop) = self
            .game
            .as_ref()
            .and_then(save_dir)
            .and_then(|dir| coop_gamedata_path(&dir))
        else {
            return;
        };
        match drop_lost_campaigns(&coop, &self.session.slots) {
            Ok(moved) => {
                for aside in moved {
                    self.log.push(format!(
                        "co-op slot {} no longer holds its campaign's save; the campaign and its second seat were moved aside ({})",
                        aside.host_slot,
                        aside
                            .seat
                            .or(aside.record)
                            .map_or_else(|| "nothing stored".to_owned(), |path| path.display().to_string())
                    ));
                }
            }
            Err(error) => self
                .log
                .push(format!("could not move a lost campaign aside: {error}")),
        }
    }

    fn ensure_seat_rounds(&mut self) {
        if !self.profile.support.saves {
            self.session.host_round = None;
            self.session.guest_round = None;
            return;
        }
        let saves = self.game.as_ref().and_then(save_dir);
        let coop = saves.as_deref().and_then(coop_gamedata_path);
        match (&coop, &self.session.host_round) {
            (Some(path), Some(round)) if round.coop_file() == path.as_path() => {}
            (Some(path), _) => self.session.host_round = Some(HostSeatRound::new(path.clone())),
            (None, _) => self.session.host_round = None,
        }
        let folder = coop
            .as_ref()
            .and_then(|path| path.parent().map(std::path::Path::to_path_buf));
        let current = self
            .session
            .guest_round
            .as_ref()
            .map(GuestSeatRound::save_folder);
        if current == Some(folder.as_deref()) {
            return;
        }
        let Some(backups) = data_dir().map(|dir| seat_backups_dir(&dir)) else {
            return;
        };
        let templates = [saves.as_deref().and_then(gamedata_path), coop.clone()]
            .into_iter()
            .flatten()
            .collect();
        self.session.guest_round = Some(GuestSeatRound::new(folder, templates, backups));
    }
}
