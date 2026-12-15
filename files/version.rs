//! Static build info for Boilsoft Video Joiner.

pub const BUILD_VERSION: &str  = "v1.0.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "1cc89c60d0f7";
pub const BUILD_TIMESTAMP: u64 = 1728248296;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Boilsoft Video Joiner", BUILD_VERSION, BUILD_CHANNEL)
}
