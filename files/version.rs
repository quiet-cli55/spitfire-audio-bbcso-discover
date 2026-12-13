//! Static build info for Spitfire Audio Bbcso Discover.

pub const BUILD_VERSION: &str  = "v4.5.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "73230604d229";
pub const BUILD_TIMESTAMP: u64 = 1763032077;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Spitfire Audio Bbcso Discover", BUILD_VERSION, BUILD_CHANNEL)
}
