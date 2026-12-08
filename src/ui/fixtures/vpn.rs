use super::State;
use crate::model::{LinkHealth, Org, Vpn, VpnRefusal, VpnServer, VpnState};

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
/// for the picker. `vpn-removed` is a Mac the dashboard removed from the mesh, and
/// `vpn-relay-warning` is a VPN that is on while its relay fails. Other fixtures carry no VPN.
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
        "removed" => {
            vpn.state = VpnState::Removed;
            vpn.device = None;
            vpn.error = Some(
                "This device was removed from the mesh. Run reoclo vpn up to add it again.".into(),
            );
        }
        "relay-warning" => {
            vpn.state = VpnState::On;
            vpn.org = Some("demo".into());
            vpn.error =
                Some("The relay did not answer. Servers reached directly still work.".into());
            vpn.servers = servers;
            for server in vpn
                .servers
                .iter_mut()
                .filter(|server| server.relayed && server.health == LinkHealth::Healthy)
            {
                server.health = LinkHealth::Stale;
            }
        }
        "helper-without-mesh" => vpn.helper.mesh = false,
        "helper-missing" => {
            vpn.helper.installed = false;
            vpn.helper.mesh = false;
        }
        "not-signed-in" => {
            s.vpn_refusal = Some(refuse("signed_out", "Sign in to Reoclo first."));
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
