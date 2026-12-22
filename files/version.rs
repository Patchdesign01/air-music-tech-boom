//! Static build info for Air Music Tech Boom.

pub const BUILD_VERSION: &str  = "v4.3.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "4785b761ce32";
pub const BUILD_TIMESTAMP: u64 = 1710586644;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Air Music Tech Boom", BUILD_VERSION, BUILD_CHANNEL)
}
