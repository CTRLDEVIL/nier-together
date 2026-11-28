mod bundled_art;
mod map_banner_art;
mod portrait_art;

use nt_launcher_core::GameProfile;

pub use bundled_art::bundled_portrait;
pub use kindred_launcher::home::{
    BannerArt, BannerArtState, BannerArtStore, CardTone, CardView, build_card, card_view,
    decode_banner_image, folder_display,
};
pub use map_banner_art::MapBannerStore;
pub use portrait_art::PortraitArtStore;

pub type GameCard = kindred_launcher::home::GameCard<GameProfile>;
