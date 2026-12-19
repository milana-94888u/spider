use std::{io::Write, path::Path, path::PathBuf};
use url::Url;

use crate::url_filename::{normalize_url, url_to_safe_name};

pub struct SavedImage {
    pub absolute_url: Url,
    pub local_path: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveImageError {
    #[error("invalid image URL {src:?}: {error}")]
    InvalidImageUrl { src: String, error: anyhow::Error },
    #[error("failed to download {src:?}: {error}")]
    Download { src: Url, error: reqwest::Error },
    #[error("failed to save {src:?} to {path}: {error}")]
    Save {
        src: Url,
        path: PathBuf,
        error: std::io::Error,
    },
}

fn download_image(image_url: &Url) -> reqwest::Result<bytes::Bytes> {
    reqwest::blocking::get(image_url.clone())?.error_for_status()?.bytes()
}

fn write_image(save_path: &Path, data: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(&save_path)?;
    file.write_all(data)
}

pub fn get_image_result(
    base_url: &Url,
    src: &str,
    base_path: &PathBuf,
) -> Result<SavedImage, SaveImageError> {
    let image_url =
        normalize_url(base_url, src).map_err(|error| SaveImageError::InvalidImageUrl {
            src: src.to_string(),
            error,
        })?;
    let resp = download_image(&image_url).map_err(|error| SaveImageError::Download {
        src: image_url.clone(),
        error,
    })?;
    let save_path = base_path.join(url_to_safe_name(&image_url));
    write_image(&save_path, &resp).map_err(|error| SaveImageError::Save {
        src: image_url.clone(),
        path: save_path.clone(),
        error,
    })?;
    Ok(SavedImage {
        absolute_url: image_url,
        local_path: save_path,
    })
}
