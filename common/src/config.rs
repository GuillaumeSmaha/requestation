use serde::{Deserialize, Serialize};

/// Capture mode for request handling
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CaptureMode {
    /// Only subdomain-based capture: dusk-sigma-cyclone-spirit.localhost
    Subdomains,
    /// Only path-based capture: /capture/<subdomain>/
    Paths,
    /// Both subdomain and path-based capture
    All,
}

impl CaptureMode {
    pub fn allows_subdomains(&self) -> bool {
        matches!(self, CaptureMode::Subdomains | CaptureMode::All)
    }

    pub fn allows_paths(&self) -> bool {
        matches!(self, CaptureMode::Paths | CaptureMode::All)
    }
}
