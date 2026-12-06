use super::State;
use crate::model::{Org, Vpn, VpnRefusal, VpnServer, VpnState};

/// Two more organizations beside the demo one, for a person who belongs to several.
fn more_orgs(s: &mut State) {
    s.orgs.extend([
        Org {
            id: "acme-platform".into(),
            slug: "acme-platform".into(),
            name: "Acme platform team".into(),
        },
        Org {
            id: "staging-lab".into(),
            slug: "staging-lab".into(),
            name: "Staging lab".into(),
        },
    ]);
}

/// The VPN review states. `--screen vpn` shows the VPN on unless the state names another, and the
/// `vpn-*` states put the same status in the panel. `vpn-orgs` and `vpn-orgs-on` add organizations
/// for the picker. Other fixtures carry no VPN.
pub(super) fn apply(s: &mut State, page: &str, case: &str, mut vpn: Vpn, servers: Vec<VpnServer>) {
    let mode = match case.strip_prefix("vpn-") {
        Some(mode) => mode,
        None if page == "vpn" => "on",
        None => return,
    };
    let refuse = |code: &str, message: &str| VpnRefusal {
        code: code.into(),
        message: message.into(),
    };
    match mode {
        "off" => {}
        "orgs" => more_orgs(s),
        "orgs-on" => {
            more_orgs(s);
            vpn.state = VpnState::On;
            vpn.org = Some("acme-platform".into());
            vpn.servers = servers;
        }
        "connecting" => {
            vpn.state = VpnState::Connecting;
            vpn.org = Some("demo".into());
        }
        "error" => {
            vpn.state = VpnState::Error;
            vpn.org = Some("demo".into());
            vpn.error = Some(
                "Could not read the device configuration from Reoclo. Check your connection and try again."
                    .into(),
            );
        }
        "helper-without-mesh" => vpn.helper.mesh = false,
        "helper-missing" => {
            vpn.helper.installed = false;
            vpn.helper.mesh = false;
        }
        "not-signed-in" => {
            s.vpn_refusal = Some(refuse("not_signed_in", "Sign in to Reoclo first."));
        }
        "unsupported" => {
            s.vpn_refusal = Some(refuse(
                "unsupported_platform",
                "The VPN runs on macOS and Linux.",
            ));
        }
        "old-daemon" => {
            s.model.vpn_missing = true;
            return;
        }
        _ => {
            vpn.state = VpnState::On;
            vpn.org = Some("demo".into());
            vpn.servers = servers;
        }
    }
    s.model.vpn = Some(vpn);
}
