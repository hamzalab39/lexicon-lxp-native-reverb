//! Static build info for Lexicon Lxp Native Reverb.

pub const BUILD_VERSION: &str  = "v1.1.29";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "74d3efdffc7a";
pub const BUILD_TIMESTAMP: u64 = 1780954979;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Lexicon Lxp Native Reverb", BUILD_VERSION, BUILD_CHANNEL)
}
