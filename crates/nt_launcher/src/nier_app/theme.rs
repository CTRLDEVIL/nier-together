use kindred_ui_style::{ConsoleStrings, GameLook, GameMark, Palette, SerifFace, Theme, TitleFace};
use nt_launcher_core::{AUTOMATA, REPLICANT};

const GARAMOND_FONT_FAMILY_NAME: &str = "EB Garamond";
const GARAMOND_FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/EBGaramond-Variable.ttf");
const UNTINTED_ART: [u8; 4] = [255, 255, 255, 255];

const NIER_GAME_LOOKS: [GameLook; 2] = [
    GameLook {
        game_id: REPLICANT.game_id,
        mark: GameMark::Circle,
        title_face: TitleFace::Serif,
    },
    GameLook {
        game_id: AUTOMATA.game_id,
        mark: GameMark::Diamond,
        title_face: TitleFace::SpacedCapitals,
    },
];

const NIER_PALETTE: Palette = Palette {
    ground: [0x1f, 0x1d, 0x18, 255],
    band: [0x25, 0x22, 0x1c, 255],
    ink: [0xd8, 0xd0, 0xb7, 255],
    ink_muted: [0xa4, 0x9c, 0x85, 255],
    ink_unavailable: [0x6d, 0x67, 0x56, 255],
    ink_on_sand: [0x1f, 0x1d, 0x18, 255],
    ink_muted_on_sand: [0x5f, 0x58, 0x48, 255],
    sand: [0xd8, 0xd0, 0xb7, 255],
    hard_shadow: [0x4d, 0x48, 0x39, 255],
    hairline: [0xd8, 0xd0, 0xb7, 38],
    hairline_strong: [0xd8, 0xd0, 0xb7, 87],
    grid_line: [0xd8, 0xd0, 0xb7, 9],
    hatch_line: [0xd8, 0xd0, 0xb7, 26],
    hatch_line_dense: [0xd8, 0xd0, 0xb7, 51],
    hover_wash: [0xd8, 0xd0, 0xb7, 15],
    ready: [0x9e, 0xc2, 0x7f, 255],
    not_ready: [0xdf, 0x8e, 0x73, 255],
    ready_on_sand: [0x3a, 0x55, 0x27, 255],
    not_ready_on_sand: [0x8e, 0x34, 0x20, 255],
    scan_line: [0x00, 0x00, 0x00, 46],
};

pub static NIER_THEME: Theme = Theme {
    palette: NIER_PALETTE,
    serif_face: SerifFace {
        family_name: GARAMOND_FONT_FAMILY_NAME,
        bytes: GARAMOND_FONT_BYTES,
    },
    art_tint: UNTINTED_ART,
    game_looks: &NIER_GAME_LOOKS,
    console_strings: ConsoleStrings {
        failed_word: "FAILED",
        lobby_label: "LOBBY",
        lobby_word: "READY",
    },
};
