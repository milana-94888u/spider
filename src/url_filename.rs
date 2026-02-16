use anyhow::Context;
use sha1::{Digest, Sha1};
use url::Url;

const MAX_READABLE_LEN: usize = 100;

// TODO split into more readable functions
pub fn url_to_safe_name(url: &Url) -> String {
    let extension = url
        .path_segments()
        .and_then(|segments| segments.last())
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, extension_candidate)| {
            extension_candidate
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
        })
        .filter(|ext| !ext.is_empty());
    // Build readable portion: host + path + query
    let mut readable = String::new();

    if let Some(host) = url.host_str() {
        readable.push_str(host);
    }

    readable.push_str(url.path());

    if let Some(query) = url.query() {
        readable.push('_');
        readable.push_str(query);
    }

    // Sanitize to filesystem-safe characters
    let sanitized: String = readable
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => c,
            _ => '_',
        })
        .collect();

    // Collapse repeated underscores
    let mut collapsed = String::new();
    let mut prev_underscore = false;

    for c in sanitized.chars() {
        if c == '_' {
            if !prev_underscore {
                collapsed.push('_');
            }
            prev_underscore = true;
        } else {
            collapsed.push(c);
            prev_underscore = false;
        }
    }

    let readable_part: String = collapsed
        .trim_matches('_')
        .chars()
        .take(MAX_READABLE_LEN)
        .collect();

    // Hash full URL for uniqueness
    let mut hasher = Sha1::new();
    hasher.update(url.as_str().as_bytes());
    let hash = format!("{:x}", hasher.finalize());
    let short_hash = &hash[..8];

    match extension {
        Some(ext) => format!("{readable_part}__{short_hash}.{ext}"),
        None => format!("{readable_part}__{short_hash}"),
    }
}

pub fn normalize_url(origin_url: &Url, target_url: &str) -> anyhow::Result<Url> {
    match Url::parse(target_url) {
        Ok(url) => Ok(url),
        Err(url::ParseError::RelativeUrlWithoutBase) => origin_url
            .join(&target_url)
            .with_context(|| format!("invalid URL")),
        Err(error) => Err(error).with_context(|| format!("invalid URL")),
    }
}
