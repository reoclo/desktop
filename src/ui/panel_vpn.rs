use super::{
    Page, State,
    panel_tunnel::note,
    primitives::*,
    vpn::{Mode, state_label, state_tone, switch},
};
use crate::{
    model::{Vpn, VpnState},
    theme::*,
};
use rune::{El, col, row, text};
use rune_kit::{Button, ControlSize, Kit};

/// The panel's VPN row: one line with the switch, then what it reaches. None while there is
/// nothing to say about the VPN, such as before the daemon answers or on a daemon without it.
pub fn view(s: &State, k: &Kit) -> Option<El> {
    if !s.vpn_row_shown() {
        return None;
    }
    let (mark, detail, action, second) = match s.vpn_mode() {
        Mode::Ready(vpn) => (
            labeled_mark(state_tone(vpn.state), state_label(vpn.state), k),
            detail(vpn, k),
            switch(vpn, s, k).key("panel-vpn-toggle"),
            reached(vpn, k)
                .into_iter()
                .chain(vpn.warning().map(|message| caution(message, k)))
                .collect(),
        ),
        Mode::NotSignedIn => (
            labeled_mark(Tone::Inactive, "Off", k),
            text("Signed out").font(HINT).color(k.c.text_muted).px(XS),
            rune::el(),
            vec![note("Sign in to use the VPN.", k.c.warning.fg)],
        ),
        _ => (
            labeled_mark(Tone::Inactive, "Off", k),
            text("Needs setup").font(HINT).color(k.c.text_muted).px(XS),
            setup(k),
            vec![note(
                "The Reoclo helper needs setting up for the VPN.",
                k.c.warning.fg,
            )],
        ),
    };
    let mut item = col().key("panel-vpn").w_full().child(
        row()
            .key("panel-vpn-line")
            .w_full()
            .h(PANEL_ROW)
            .gap(SM)
            .center_y()
            .child(mark)
            .child(
                text("VPN")
                    .font(BODY)
                    .color(k.c.text_base)
                    .w(PANEL_NAME)
                    .min_w(0.0),
            )
            .child(detail.grow(1.0).min_w(0.0))
            .child(row().w(PANEL_ACTION).justify_end().center_y().child(action)),
    );
    for line in second {
        item = item.child(line);
    }
    Some(item)
}

/// The organization and this Mac's address while the VPN is on; its state otherwise.
fn detail(vpn: &Vpn, k: &Kit) -> El {
    match (vpn.state, &vpn.device) {
        (VpnState::On, Some(device)) => {
            let line = format!(
                "{} {}",
                vpn.org.as_deref().unwrap_or_default(),
                device.address
            );
            text(line.clone())
                .font(MONO)
                .color(k.c.text_muted)
                .truncate()
                .help_when_truncated(line)
                .px(XS)
        }
        (state, _) => text(state_label(state))
            .font(HINT)
            .color(k.c.text_muted)
            .px(XS),
    }
}

/// How many servers the VPN reaches and how many of those links are healthy, or why it stopped.
fn reached(vpn: &Vpn, k: &Kit) -> Option<El> {
    let line = |tone, message: &str| {
        row()
            .w_full()
            .min_w(0.0)
            .pl(LG)
            .pb(XS)
            .child(indicator(tone, message, k))
    };
    match vpn.state {
        VpnState::On if vpn.servers.is_empty() => {
            Some(line(Tone::Inactive, "No servers yet").key("panel-vpn-reach"))
        }
        VpnState::On => {
            let total = vpn.servers.len();
            let healthy = vpn.healthy();
            let tone = if healthy == total {
                Tone::Success
            } else {
                Tone::Warning
            };
            let noun = if total == 1 { "server" } else { "servers" };
            Some(line(tone, &format!("{healthy} of {total} {noun} healthy")).key("panel-vpn-reach"))
        }
        VpnState::Error => Some(note(
            vpn.error.as_deref().unwrap_or("The VPN stopped."),
            k.c.danger.fg,
        )),
        VpnState::Off | VpnState::Removed | VpnState::Connecting => None,
    }
}

/// A problem the VPN works through, or the Mac's removal. It wraps, since its end may be the part
/// that says what to do.
fn caution(message: &str, k: &Kit) -> El {
    text(message)
        .key("panel-vpn-warning")
        .font(HINT)
        .color(k.c.warning.fg)
        .wrap()
        .selectable(true)
        .w_full()
        .min_w(0.0)
        .pl(LG)
        .pb(XS)
}

/// The helper is set up in the main window, where the confirmation and its password prompt fit.
fn setup(k: &Kit) -> El {
    Button::new("Set up")
        .control_size(ControlSize::Small)
        .help("Open the VPN page to set up the Reoclo helper")
        .on_press_tx(|s: &mut State, tx| {
            if let Some(handle) = &s.window_handle {
                handle.update(|s, _| s.show_page(Page::Vpn));
                handle.set_dock_icon(true);
                handle.open();
                tx.close_window();
            }
        })
        .build(k)
        .border(RULE, k.c.border_strong)
        .key("panel-vpn-setup")
}
