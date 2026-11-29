use nt_launcher::app::Role;
use nt_launcher::logs::{game_log_name, launcher_log_name};

#[test]
fn log_names_follow_the_role() {
    assert_eq!(game_log_name(Role::Host), "game-host.log");
    assert_eq!(game_log_name(Role::Guest), "game-guest.log");
    assert_eq!(launcher_log_name(Role::Host), "launcher-host.log");
    assert_eq!(launcher_log_name(Role::Guest), "launcher-guest.log");
}
