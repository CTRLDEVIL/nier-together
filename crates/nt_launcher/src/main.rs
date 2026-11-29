#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    kindred_launcher::window::run(nt_launcher::nier_app::nier_config())
}
