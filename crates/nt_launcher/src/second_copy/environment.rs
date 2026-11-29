use kindred_launcher_core::second_copy::copy_environment as copy_environment_for;
use replicant_proto::NIER_ENV_PREFIXES;

use crate::game_link::StartSetting;
use crate::second_copy::{
    CHARACTER_ENV, PARTNER_CHARACTER_ENV, ROLE_ENV, START_ENV, START_INDEX_ENV, START_SLOT_ENV,
    STORY_ENV,
};

pub fn character_environment(
    role_text: &str,
    character_id: &str,
    partner_character_id: Option<&str>,
) -> Vec<(String, String)> {
    let mut envs = vec![
        (ROLE_ENV.to_owned(), role_text.to_owned()),
        (CHARACTER_ENV.to_owned(), character_id.to_owned()),
    ];
    if let Some(partner) = partner_character_id {
        envs.push((PARTNER_CHARACTER_ENV.to_owned(), partner.to_owned()));
    }
    envs
}

pub fn start_environment(start: StartSetting) -> Vec<(String, String)> {
    vec![
        (START_ENV.to_owned(), start.choice.link_text().to_owned()),
        (START_INDEX_ENV.to_owned(), start.index.to_string()),
        (START_SLOT_ENV.to_owned(), start.slot.to_string()),
        (STORY_ENV.to_owned(), start.story_link_text().to_owned()),
    ]
}

pub fn copy_environment(
    link_port: u16,
    name: &str,
    boot_slot: Option<u8>,
    new_game: Option<(u8, &str)>,
) -> Vec<(String, String)> {
    copy_environment_for(NIER_ENV_PREFIXES, link_port, name, boot_slot, new_game)
}
