use nt_theme::NIER_THEME;

#[test]
fn the_ground_and_ink_are_the_sand_look() {
    let palette = NIER_THEME.palette;
    assert_eq!(palette.ground, [0x1f, 0x1d, 0x18, 255]);
    assert_eq!(palette.ink, [0xd8, 0xd0, 0xb7, 255]);
    assert_eq!(palette.ready, [0x9e, 0xc2, 0x7f, 255]);
    assert_eq!(palette.not_ready, [0xdf, 0x8e, 0x73, 255]);
}

#[test]
fn ink_on_sand_is_the_ground_and_sand_is_the_ink() {
    let palette = NIER_THEME.palette;
    assert_eq!(palette.ink_on_sand, palette.ground);
    assert_eq!(palette.sand, palette.ink);
}

#[test]
fn every_faint_line_is_the_ink_made_transparent() {
    let palette = NIER_THEME.palette;
    for faint in [
        palette.hairline,
        palette.hairline_strong,
        palette.hatch_line,
        palette.hover_wash,
    ] {
        assert_eq!(faint[..3], palette.ink[..3]);
        assert!(faint[3] < 255);
    }
}

#[test]
fn inks_fade_from_full_to_unavailable() {
    let palette = NIER_THEME.palette;
    for channel in 0..3 {
        assert!(palette.ink[channel] > palette.ink_muted[channel]);
        assert!(palette.ink_muted[channel] > palette.ink_unavailable[channel]);
        assert!(palette.ink_unavailable[channel] > palette.band[channel]);
    }
    assert!(palette.hard_shadow[0] > palette.ground[0]);
}

#[test]
fn each_nier_game_has_its_own_look() {
    assert_eq!(NIER_THEME.look_of("replicant").game_id, "replicant");
    assert_eq!(NIER_THEME.look_of("automata").game_id, "automata");
}
