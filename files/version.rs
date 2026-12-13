//! Static build info for Xilinx Vivado.

pub const BUILD_VERSION: &str  = "v2.2.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "fd8e32e8a29b";
pub const BUILD_TIMESTAMP: u64 = 1772347727;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Xilinx Vivado", BUILD_VERSION, BUILD_CHANNEL)
}
