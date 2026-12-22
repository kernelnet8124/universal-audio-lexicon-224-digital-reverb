//! Static build info for Universal Audio Lexicon 224 Digital Reverb.

pub const BUILD_VERSION: &str  = "v2.2.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e12abe597de9";
pub const BUILD_TIMESTAMP: u64 = 1758201430;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Universal Audio Lexicon 224 Digital Reverb", BUILD_VERSION, BUILD_CHANNEL)
}
