const BUNDLED_PORTRAITS: [(&str, &str, &[u8]); 0] = [];

/// An image of one character built into the launcher, from `assets/art/<game>-<character>.*`. None is bundled
/// yet; an entry here wins over the seat's crop of the key art.
pub fn bundled_portrait(game_id: &str, character_id: &str) -> Option<&'static [u8]> {
    BUNDLED_PORTRAITS
        .iter()
        .find(|(game, character, _)| *game == game_id && *character == character_id)
        .map(|(_, _, bytes)| *bytes)
}
