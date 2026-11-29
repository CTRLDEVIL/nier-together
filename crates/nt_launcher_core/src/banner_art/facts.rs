use kindred_launcher_core::banner_art::BannerFacts;

use crate::profile::game_by_id;

pub fn banner_facts(game_id: &str) -> BannerFacts {
    game_by_id(game_id).banner()
}
