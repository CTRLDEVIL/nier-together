mod detect;
mod game_install;

pub use detect::detect_game;
pub use game_install::GameInstall;
pub use kindred_launcher_core::steam::{
    VdfError, VdfNode, candidate_steam_roots, find_game, hide_console_window,
    install_from_game_dir, library_paths, manifest_install_dir, parse_reg_query_value, parse_vdf,
    read_registry_steam_path, steam_roots,
};
