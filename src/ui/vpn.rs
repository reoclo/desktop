mod servers;
use super::{
    State,
    form::controls::{Picker, picker},
    primitives::*,
};
use crate::{
    model::{Vpn, VpnRefusal, VpnState},
    theme::*,
};
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::{Button, ComboboxOption, Kit, Switch};

/// What the VPN page and the panel's VPN row have to say, from the daemon's status and last refusal.
pub(super) enum Mode<'a> {
    /// The daemon has no VPN routes, so the CLI behind it is older than the VPN.
    TooOld,
    Unsupported(&'a str),
    NotSignedIn,
    /// The hosts helper is missing, or too old to run the mesh.
    Helper {
        installed: bool,
    },
    /// The daemon has not answered yet.
    Loading,
    Ready(&'a Vpn),
}

impl State {
    pub(super) fn vpn_mode(&self) -> Mode<'_> {
        if self.model.vpn_missing {
            return Mode::TooOld;
        }
        let vpn = self.model.vpn.as_ref();
        if let Some(refusal) = &self.vpn_refusal {
            if refusal.unsupported_platform() {
                return Mode::Unsupported(&refusal.message);
            }
            if refusal.not_signed_in() {
                return Mode::NotSignedIn;
            }
            if refusal.helper_missing() || refusal.helper_without_mesh() {
                return Mode::Helper {
                    installed: refusal.helper_without_mesh(),
                };
            }
        }
        match vpn {
            None => Mode::Loading,
            Some(vpn) if !vpn.helper_ready() => Mode::Helper {
                installed: vpn.helper.installed,
            },
            Some(vpn) => Mode::Ready(vpn),
        }
    }

    /// The panel's VPN row, which needs live data and something to say about the VPN.
    pub(super) fn vpn_row_shown(&self) -> bool {
        self.current_data()
            && matches!(
                self.vpn_mode(),
                Mode::Ready(_) | Mode::Helper { .. } | Mode::NotSignedIn
            )
    }

    /// A VPN switch is in flight, so the switch waits for its answer.
    pub(super) fn vpn_pending(&self) -> bool {
        self.pending.contains("/v1/vpn/up") || self.pending.contains("/v1/vpn/down")
    }

    /// The organization the switch joins: the one chosen on the VPN page, else the one the daemon
    /// last tried, else the app's current organization. A choice no longer in the list is dropped.
    pub(super) fn vpn_org_choice(&self) -> &str {
        let chosen = self.orgs.iter().find(|org| org.slug == self.vpn_org);
        chosen
            .map(|org| org.slug.as_str())
            .or_else(|| self.model.vpn.as_ref().and_then(|vpn| vpn.org.as_deref()))
            .unwrap_or(&self.org)
    }

    /// Turns the VPN on for the chosen organization, or off, under the app's profile.
    pub fn vpn_toggle(&mut self) {
        if self.model.vpn.as_ref().is_some_and(Vpn::wanted) {
            let body = self.with_profile(serde_json::json!({}));
            self.request("POST", "/v1/vpn/down", Some(body));
        } else if self.vpn_org_choice().is_empty() {
            self.error = Some("No organization is available for the VPN yet.".into());
        } else {
            let body = self.with_profile(serde_json::json!({ "org": self.vpn_org_choice() }));
            self.request("POST", "/v1/vpn/up", Some(body));
        }
    }

    /// A refusal of a VPN request. A 404 means the daemon has no VPN routes; a 401 means the
    /// profile has no session. Any other refusal is kept by its code, and the next status, reply
    /// or event clears it.
    pub(super) fn vpn_refused(&mut self, status: u16, code: String, message: String) {
        if status == 404 {
            self.model.vpn_missing = true;
            self.model.vpn = None;
            self.vpn_refusal = None;
        } else {
            let code = if status == 401 {
                "signed_out".into()
            } else {
                code
            };
            self.vpn_refusal = Some(VpnRefusal { code, message });
        }
    }

    pub(super) fn open_vpn_setup(&mut self) {
        self.modal = Some("vpn-setup".into());
    }
}

pub(super) fn state_tone(state: VpnState) -> Tone {
    match state {
        VpnState::Off | VpnState::Removed => Tone::Inactive,
        VpnState::Connecting => Tone::Info,
        VpnState::On => Tone::Success,
        VpnState::Error => Tone::Danger,
    }
}

pub(super) fn state_label(state: VpnState) -> &'static str {
    match state {
        VpnState::Off | VpnState::Removed => "Off",
        VpnState::Connecting => "Connecting",
        VpnState::On => "On",
        VpnState::Error => "Error",
    }
}

pub(super) fn switch(vpn: &Vpn, s: &State, k: &Kit) -> El {
    Switch::new(vpn.wanted())
        .label("Run VPN")
        .hide_label()
        .disabled(s.vpn_pending())
        .on_toggle(|s: &mut State| s.vpn_toggle())
        .build(k)
}

pub fn view(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut body = col()
        .w_full()
        .max_w(CONTENT_MAX)
        .padding(if s.compact { LG } else { XL })
        .gap(XL);
    match s.vpn_mode() {
        Mode::Loading => return super::skeleton::view(s, k),
        Mode::Ready(vpn) => body = ready(body, vpn, s, k, layer),
        mode => {
            body = body.child(title("VPN", None, k));
            if let Some(error) = s.error.as_ref().filter(|_| s.modal.is_none()) {
                body = body.child(alert(error, k));
            }
            body = body.child(unavailable(mode, s, k));
        }
    }
    k.scroll_bar(
        col()
            .key("vpn-scroll")
            .w_full()
            .h_full()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(body),
    )
}

fn summary(vpn: &Vpn) -> &'static str {
    match vpn.state {
        VpnState::Off | VpnState::Removed => "Reach your servers by their private addresses.",
        VpnState::Connecting => "Setting up the connection to your servers.",
        VpnState::On => "This Mac reaches your servers by their private addresses.",
        VpnState::Error => "The connection did not come up.",
    }
}

/// Which organization's mesh this Mac joins, for a person in more than one. The daemon runs one
/// VPN at a time, so the choice is locked while it is on or connecting.
fn organization(vpn: &Vpn, s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let options: Vec<_> = s
        .orgs
        .iter()
        .map(|org| {
            let mut option = ComboboxOption::new(&org.slug, &org.slug);
            option.detail = org.name.clone();
            option
        })
        .collect();
    let locked = vpn.wanted();
    let current = if locked {
        vpn.org.as_deref().unwrap_or_default()
    } else {
        s.vpn_org_choice()
    };
    let control = picker(
        Picker {
            key: "vpn-org",
            label: "Organization",
            placeholder: "Choose an organization",
            search: "Search organizations",
            options: &options,
            current: Some(current).filter(|slug| !slug.is_empty()),
            disabled: locked || s.vpn_pending(),
            width: FORM_COLUMN,
        },
        &s.vpn_org_picker,
        |s: &mut State| &mut s.vpn_org_picker,
        |s: &mut State, slug, _| {
            s.vpn_org = slug.into();
            s.vpn_org_picker.close();
        },
        k,
        layer,
    );
    let mut block = col()
        .key("vpn-organization")
        .w(FORM_COLUMN)
        .gap(XS)
        .child(text("Organization").font(LABEL).color(k.c.text_muted))
        .child(control);
    if locked {
        block = block.child(
            text("Turn the VPN off to change organization.")
                .font(LABEL)
                .color(k.c.text_muted),
        );
    }
    block
}

fn ready(mut body: El, vpn: &Vpn, s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let header = row()
        .w_full()
        .center_y()
        .gap(LG)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(title("VPN", Some(summary(vpn)), k)),
        )
        .child(
            row()
                .gap(LG)
                .center_y()
                .child(indicator(state_tone(vpn.state), state_label(vpn.state), k).key("vpn-state"))
                .child(switch(vpn, s, k).key("vpn-toggle")),
        );
    body = body.child(header);
    let problem = vpn
        .error
        .as_deref()
        .or(s.vpn_refusal.as_ref().map(|r| r.message.as_str()))
        .filter(|_| vpn.state == VpnState::Error || s.vpn_refusal.is_some());
    if let Some(message) = problem {
        body = body.child(alert(message, k).key("vpn-error"));
    } else if let Some(error) = s.error.as_ref().filter(|_| s.modal.is_none()) {
        body = body.child(alert(error, k));
    }
    if let Some(message) = vpn.warning() {
        body = body.child(warning(message, k).key("vpn-warning"));
    }
    let several = s.orgs.len() > 1;
    if several {
        body = body.child(organization(vpn, s, k, layer));
    }
    let device = vpn.device.as_ref();
    let reached = match (vpn.state, vpn.servers.len()) {
        (VpnState::On, 0) => "No servers yet".to_owned(),
        (VpnState::On, total) => format!("{} of {total} healthy", vpn.healthy()),
        _ => "None".to_owned(),
    };
    let mut facts = col()
        .equal_columns(if s.compact { 2 } else { 4 })
        .gap(LG)
        .w_full();
    if !several {
        facts = facts.child(field(
            "Organization",
            vpn.org.as_deref().unwrap_or("Not set"),
            k,
        ));
    }
    body.child(
        facts
            .child(field(
                "Device",
                device.map_or("Not set", |d| d.name.as_str()),
                k,
            ))
            .child(field(
                "Address",
                device.map_or("Not set", |d| d.address.as_str()),
                k,
            ))
            .child(
                col()
                    .w_full()
                    .min_w(0.0)
                    .gap(XS)
                    .child(text("Servers").font(LABEL).color(k.c.text_muted))
                    .child(text(reached).font(BODY).color(k.c.text_base).truncate()),
            ),
    )
    .child(rule(k))
    .child(servers::view(vpn, s, k))
}

fn unavailable(mode: Mode<'_>, s: &State, k: &Kit) -> El {
    let (heading, detail) = match mode {
        Mode::TooOld => (
            "The VPN needs a newer CLI",
            "The reoclo daemon on this Mac does not support the VPN yet. Update the reoclo CLI and restart the daemon.",
        ),
        Mode::Unsupported(message) => ("The VPN is not available here", message),
        Mode::NotSignedIn => (
            "Sign in to use the VPN",
            "The VPN connects this Mac as one of your organization's devices, so the daemon needs your sign-in first.",
        ),
        Mode::Helper { installed: false } => (
            "The Reoclo helper is not installed",
            "The VPN needs the helper to create its network interface. Setup asks for an administrator password.",
        ),
        Mode::Helper { installed: true } => (
            "The Reoclo helper needs an update",
            "The installed helper cannot run the VPN yet. Setting it up again asks for an administrator password.",
        ),
        Mode::Loading | Mode::Ready(_) => return el(),
    };
    let mut block = col()
        .key("vpn-unavailable")
        .role("status")
        .w_full()
        .gap(MD)
        .child(
            col()
                .gap(SM)
                .child(
                    text(heading)
                        .role("heading")
                        .font(HEADING)
                        .color(k.c.text_base),
                )
                .child(
                    text(detail)
                        .font(BODY)
                        .color(k.c.text_muted)
                        .wrap()
                        .max_w(640.0),
                ),
        );
    match mode {
        Mode::TooOld => {
            if let Some(command) = s.cli_upgrade_command() {
                block = block.child(field("Run from Terminal", &command, k));
            }
        }
        Mode::NotSignedIn => {
            block = block.child(
                row().child(
                    Button::new("Sign in")
                        .on_press(State::sign_in)
                        .primary(k)
                        .key("vpn-sign-in"),
                ),
            );
        }
        Mode::Helper { .. } => {
            block = block.child(
                row().child(
                    Button::new("Set up helper")
                        .disabled(s.busy)
                        .on_press(State::open_vpn_setup)
                        .primary(k)
                        .key("vpn-setup"),
                ),
            );
        }
        _ => {}
    }
    block
}

impl State {
    /// How to update the CLI this Mac runs, when the app knows where it is.
    fn cli_upgrade_command(&self) -> Option<String> {
        match &self.cli {
            Some(crate::cli::Cli::Ready { path, .. } | crate::cli::Cli::TooOld { path, .. }) => {
                Some(crate::cli::upgrade_command(path).to_owned())
            }
            _ => None,
        }
    }
}
