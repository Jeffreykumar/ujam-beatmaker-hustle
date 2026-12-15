//! Static build info for Ujam Beatmaker Hustle.

pub const BUILD_VERSION: &str  = "v3.4.29";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e22c1df192a0";
pub const BUILD_TIMESTAMP: u64 = 1776281497;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ujam Beatmaker Hustle", BUILD_VERSION, BUILD_CHANNEL)
}
