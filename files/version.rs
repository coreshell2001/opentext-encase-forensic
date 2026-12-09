//! Static build info for Opentext Encase Forensic.

pub const BUILD_VERSION: &str  = "v2.9.27";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "692739d741fb";
pub const BUILD_TIMESTAMP: u64 = 1782849431;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Opentext Encase Forensic", BUILD_VERSION, BUILD_CHANNEL)
}
