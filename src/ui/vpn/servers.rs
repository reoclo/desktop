use super::super::{State, primitives::*};
use crate::{
    model::{LinkHealth, Vpn, VpnServer, VpnState},
    theme::*,
};
use rune::{El, col, row, text};
use rune_kit::Kit;

const ADDRESS_WIDTH: f32 = 112.0;
const PATH_WIDTH: f32 = 72.0;
const HANDSHAKE_WIDTH: f32 = 112.0;
const HEALTH_WIDTH: f32 = 128.0;

pub(super) fn view(vpn: &Vpn, s: &State, k: &Kit) -> El {
    let section = col().key("vpn-servers").w_full().gap(MD).child(
        text("Servers")
            .role("heading")
            .font(HEADING)
            .color(k.c.text_base),
    );
    if vpn.servers.is_empty() {
        let message = if vpn.state == VpnState::On {
            "No servers in this organization have joined the network yet."
        } else {
            "Servers appear here while the VPN is on."
        };
        return section.child(text(message).font(BODY).color(k.c.text_muted).wrap());
    }
    let narrow = s.viewport_width < NARROW_WIDTH;
    let mut table = col().key("vpn-server-rows").w_full();
    if !narrow {
        table = table.child(
            line(
                header("Server", k).grow(1.0).min_w(0.0),
                header("Address", k).w(ADDRESS_WIDTH),
                header("Path", k).w(PATH_WIDTH),
                header("Last handshake", k).w(HANDSHAKE_WIDTH),
                header("Health", k).w(HEALTH_WIDTH),
            )
            .key("vpn-servers-columns"),
        );
    }
    for server in &vpn.servers {
        table = table.child(rule(k)).child(if narrow {
            compact(server, k)
        } else {
            wide(server, k)
        });
    }
    section.child(table)
}

fn header(label: &str, k: &Kit) -> El {
    text(label).font(LABEL).color(k.c.text_muted)
}

fn line(name: El, address: El, path: El, handshake: El, health: El) -> El {
    row()
        .w_full()
        .h(CONTROL)
        .gap(MD)
        .center_y()
        .child(name)
        .child(address)
        .child(path)
        .child(handshake)
        .child(health)
}

fn tone(health: LinkHealth) -> Tone {
    match health {
        LinkHealth::Healthy => Tone::Success,
        LinkHealth::Stale => Tone::Warning,
        LinkHealth::Never | LinkHealth::Unknown => Tone::Inactive,
    }
}

fn path(server: &VpnServer) -> &'static str {
    if server.relayed { "Relayed" } else { "Direct" }
}

/// The last handshake as a UTC time. The daemon's health says how fresh it is, and a time that
/// does not move on its own never reads as fresher than it is.
fn handshake(server: &VpnServer) -> String {
    let Some(at) = server.last_handshake_at.as_deref() else {
        return "Never".into();
    };
    match time::OffsetDateTime::parse(at, &time::format_description::well_known::Rfc3339) {
        Ok(at) => {
            let at = at.to_offset(time::UtcOffset::UTC);
            format!("{:02}:{:02}:{:02} UTC", at.hour(), at.minute(), at.second())
        }
        Err(_) => at.to_owned(),
    }
}

fn name(server: &VpnServer, k: &Kit) -> El {
    text(&server.name)
        .font(BODY)
        .color(k.c.text_base)
        .truncate()
        .help_when_truncated(&server.name)
        .min_w(0.0)
}

fn address(server: &VpnServer, k: &Kit) -> El {
    text(&server.address)
        .font(MONO)
        .color(k.c.text_muted)
        .truncate()
        .selectable(true)
        .min_w(0.0)
}

fn last(server: &VpnServer, k: &Kit) -> El {
    let shown = text(handshake(server))
        .font(if server.last_handshake_at.is_some() {
            MONO
        } else {
            HINT
        })
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0);
    match &server.last_handshake_at {
        Some(at) => shown.help(at.clone()),
        None => shown,
    }
}

fn wide(server: &VpnServer, k: &Kit) -> El {
    line(
        name(server, k).grow(1.0),
        address(server, k).w(ADDRESS_WIDTH),
        text(path(server))
            .font(BODY)
            .color(k.c.text_muted)
            .w(PATH_WIDTH),
        last(server, k).w(HANDSHAKE_WIDTH),
        indicator(tone(server.health), server.health.label(), k).w(HEALTH_WIDTH),
    )
    .key(format!("vpn-server-{}", server.name))
}

/// Two lines for a narrow window: the name and its health, then the address, path and handshake.
fn compact(server: &VpnServer, k: &Kit) -> El {
    col()
        .key(format!("vpn-server-{}", server.name))
        .w_full()
        .py(SM)
        .gap(XS)
        .child(
            row()
                .w_full()
                .gap(MD)
                .center_y()
                .child(name(server, k).grow(1.0))
                .child(indicator(tone(server.health), server.health.label(), k)),
        )
        .child(
            row()
                .w_full()
                .gap(MD)
                .center_y()
                .child(address(server, k).shrink())
                .child(text(path(server)).font(HINT).color(k.c.text_muted))
                .child(last(server, k).shrink()),
        )
}
