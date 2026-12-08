use serde::{Deserialize, Serialize};

/// Where the VPN stands, as the daemon reports it. A state this app does not know reads as off.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VpnState {
    Connecting,
    On,
    Error,
    /// The device was removed from the organization's mesh. The daemon stopped the VPN and
    /// deleted its key, and turning the VPN on enrolls the Mac again.
    Removed,
    #[default]
    #[serde(other)]
    Off,
}

/// How recently a server's link completed a handshake.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LinkHealth {
    Healthy,
    Stale,
    Never,
    #[default]
    #[serde(other)]
    Unknown,
}

impl LinkHealth {
    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => "Healthy",
            Self::Stale => "Stale",
            Self::Never => "Never connected",
            Self::Unknown => "Unknown",
        }
    }
}

/// This Mac, once it has enrolled in the organization.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct VpnDevice {
    pub id: String,
    pub name: String,
    pub address: String,
}

/// What the hosts helper can do for the mesh.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct VpnHelper {
    pub installed: bool,
    pub mesh: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct VpnServer {
    pub name: String,
    pub address: String,
    pub relayed: bool,
    pub last_handshake_at: Option<String>,
    pub health: LinkHealth,
}

/// The body of `GET /v1/vpn`, of both `POST /v1/vpn/*` replies and of the `vpn` event.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Vpn {
    pub state: VpnState,
    pub error: Option<String>,
    pub org: Option<String>,
    pub device: Option<VpnDevice>,
    pub helper: VpnHelper,
    pub servers: Vec<VpnServer>,
}

/// What the VPN page and the panel say once the device is gone from the mesh. The daemon's own
/// `error` for this state names a command, which a switch makes unnecessary.
const REMOVED_NOTICE: &str =
    "This Mac was removed from your organization's network. Turn the VPN on to add it again.";

impl Vpn {
    /// A secondary line under the state, for a VPN that is not failing: the Mac was removed, or the
    /// relay is down while servers reached directly still work (state on with an `error`).
    pub fn warning(&self) -> Option<&str> {
        match self.state {
            VpnState::Removed => Some(REMOVED_NOTICE),
            VpnState::On => self.error.as_deref().filter(|error| !error.is_empty()),
            _ => None,
        }
    }

    /// The helper can run the mesh, so the switch can be offered.
    pub fn helper_ready(&self) -> bool {
        self.helper.installed && self.helper.mesh
    }

    /// The switch shows what the person asked for: on while the VPN is up or coming up.
    pub fn wanted(&self) -> bool {
        matches!(self.state, VpnState::On | VpnState::Connecting)
    }

    pub fn healthy(&self) -> usize {
        self.servers
            .iter()
            .filter(|server| server.health == LinkHealth::Healthy)
            .count()
    }
}

/// A refusal of `POST /v1/vpn/up` or `/down`, by the code the daemon gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VpnRefusal {
    pub code: String,
    pub message: String,
}

impl VpnRefusal {
    pub fn helper_missing(&self) -> bool {
        self.code == "helper_missing"
    }

    pub fn helper_without_mesh(&self) -> bool {
        self.code == "helper_without_mesh"
    }

    /// The profile the request named has no session: `signed_out`, or `not_signed_in` from a
    /// daemon that does not take a profile.
    pub fn not_signed_in(&self) -> bool {
        matches!(self.code.as_str(), "signed_out" | "not_signed_in")
    }

    pub fn unsupported_platform(&self) -> bool {
        self.code == "unsupported_platform"
    }
}
