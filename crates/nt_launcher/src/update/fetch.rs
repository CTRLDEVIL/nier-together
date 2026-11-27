use std::path::Path;

use kindred_launcher_core::update::{
    ManifestFile, UpdateError, download_verified as download_verified_as, http_get as http_get_as,
};

use crate::nier_app::NIER_APP;

pub fn http_get(url: &str, max_bytes: u64) -> Result<Vec<u8>, UpdateError> {
    http_get_as(url, max_bytes, &NIER_APP.user_agent())
}

pub fn download_verified(
    url: &str,
    expected: &ManifestFile,
    destination: &Path,
) -> Result<(), UpdateError> {
    download_verified_as(url, expected, destination, &NIER_APP.user_agent())
}
