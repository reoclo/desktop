use reoclo_desktop::control::{self, Client};
use reoclo_desktop::fake::FakeDaemon;
use reoclo_desktop::model::{LinkHealth, Vpn, VpnState};
use reoclo_desktop::reducer::Model;
use reoclo_desktop::ui::{Fault, Request, State, view};
use rune::{Env, Runtime};
use serde_json::{Value, json};
use std::time::Duration;

const STATUS: &str = r#"{
    "state": "on", "error": null, "org": "demo",
    "device": {"id": "d1", "name": "laptop", "address": "100.80.0.3"},
    "helper": {"installed": true, "mesh": true},
    "servers": [
        {"name": "web-1", "address": "100.64.0.1", "relayed": false,
         "last_handshake_at": "2026-12-05T10:00:00Z", "health": "healthy"},
        {"name": "db-1", "address": "100.64.0.2", "relayed": true,
         "last_handshake_at": null, "health": "never"}
    ]
}"#;

fn runtime(state: State, size: (f32, f32)) -> Runtime<State> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    rt.frame(0.0);
    rt
}

fn page(case: &str) -> Runtime<State> {
    runtime(State::fixture("vpn", case).unwrap(), (1100.0, 760.0))
}

fn panel(case: &str) -> Runtime<State> {
    runtime(State::fixture("panel", case).unwrap(), (340.0, 620.0))
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.02);
}

fn has_key(rt: &Runtime<State>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

fn shows(rt: &Runtime<State>, text: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.text.as_deref().is_some_and(|shown| shown.contains(text)))
}

fn request(method: &str, path: &str) -> Request {
    Request {
        method: method.into(),
        path: path.into(),
        body: None,
    }
}

fn refusal(status: u16, code: &str, message: &str) -> Fault {
    Fault::from(control::Error::Api {
        status,
        code: code.into(),
        message: message.into(),
        state: None,
    })
}

#[test]
fn the_status_body_decodes_as_the_daemon_sends_it() {
    let vpn: Vpn = serde_json::from_str(STATUS).unwrap();
    assert_eq!(vpn.state, VpnState::On);
    assert_eq!(vpn.org.as_deref(), Some("demo"));
    assert_eq!(vpn.device.as_ref().unwrap().address, "100.80.0.3");
    assert!(vpn.helper_ready());
    assert_eq!(vpn.servers.len(), 2);
    assert!(vpn.servers[1].relayed);
    assert_eq!(vpn.servers[1].last_handshake_at, None);
    assert_eq!(vpn.servers[1].health, LinkHealth::Never);
    assert_eq!(vpn.healthy(), 1);
}

#[test]
fn a_sparse_or_newer_status_still_decodes() {
    let off: Vpn = serde_json::from_str(r#"{"state":"off"}"#).unwrap();
    assert_eq!(off.state, VpnState::Off);
    assert!(!off.helper_ready());
    assert!(off.servers.is_empty());
    let newer: Vpn = serde_json::from_str(
        r#"{"state":"paused","future":1,"servers":[{"name":"a","health":"degraded"}]}"#,
    )
    .unwrap();
    assert_eq!(newer.state, VpnState::Off);
    assert_eq!(newer.servers[0].health, LinkHealth::Unknown);
}

#[test]
fn a_connecting_vpn_counts_as_wanted_and_an_error_does_not() {
    let wanted = |state: &str| {
        serde_json::from_str::<Vpn>(&format!(r#"{{"state":"{state}"}}"#))
            .unwrap()
            .wanted()
    };
    assert!(wanted("on"));
    assert!(wanted("connecting"));
    assert!(!wanted("off"));
    assert!(!wanted("error"));
}

#[test]
fn the_vpn_event_replaces_the_status() {
    let mut model = Model::default();
    assert!(model.vpn.is_none());
    model.apply("vpn", STATUS).unwrap();
    assert_eq!(model.vpn.as_ref().unwrap().servers.len(), 2);
    model
        .apply("vpn", r#"{"state":"off","org":null,"servers":[]}"#)
        .unwrap();
    assert_eq!(model.vpn.as_ref().unwrap().state, VpnState::Off);
    assert!(model.vpn.as_ref().unwrap().servers.is_empty());
}

#[test]
fn an_unreadable_vpn_event_is_reported_and_keeps_the_last_status() {
    let mut state = State::fixture("vpn", "vpn-on").unwrap();
    state.apply_event("vpn", r#"{"state":7}"#);
    assert!(
        state
            .error
            .as_deref()
            .unwrap()
            .contains("Invalid daemon event")
    );
    assert_eq!(state.model.vpn.as_ref().unwrap().state, VpnState::On);
}

#[test]
fn the_switch_asks_for_the_current_organization() {
    let mut rt = page("vpn-off");
    click(&mut rt, "vpn-toggle");
    let sent = rt.state.outbox.pop().unwrap();
    assert_eq!(
        (sent.method.as_str(), sent.path.as_str()),
        ("POST", "/v1/vpn/up")
    );
    assert_eq!(sent.body, Some(json!({"org": "demo"})));
}

#[test]
fn the_switch_turns_an_active_or_connecting_vpn_off() {
    for case in ["vpn-on", "vpn-connecting"] {
        let mut rt = page(case);
        click(&mut rt, "vpn-toggle");
        let sent = rt.state.outbox.pop().unwrap();
        assert_eq!(sent.path, "/v1/vpn/down", "{case}");
        assert_eq!(sent.body, Some(json!({})), "{case}");
    }
}

#[test]
fn an_error_leaves_the_switch_off_so_it_retries() {
    let mut rt = page("vpn-error");
    click(&mut rt, "vpn-toggle");
    assert_eq!(rt.state.outbox.pop().unwrap().path, "/v1/vpn/up");
}

#[test]
fn the_panel_switch_sends_the_same_requests() {
    let mut rt = panel("vpn-off");
    click(&mut rt, "panel-vpn-toggle");
    assert_eq!(rt.state.outbox.pop().unwrap().path, "/v1/vpn/up");
    let mut rt = panel("vpn-on");
    click(&mut rt, "panel-vpn-toggle");
    assert_eq!(rt.state.outbox.pop().unwrap().path, "/v1/vpn/down");
}

#[test]
fn the_panel_counts_the_servers_the_vpn_reaches_and_how_many_are_healthy() {
    let rt = panel("vpn-on");
    assert!(shows(&rt, "2 of 4 servers healthy"));
    assert!(shows(&rt, "demo 100.80.0.3"));
    assert!(!has_key(&panel("vpn-off"), "panel-vpn-reach"));
}

#[test]
fn a_switch_without_a_known_organization_says_so() {
    let mut state = State::fixture("vpn", "vpn-off").unwrap();
    state.org.clear();
    state.vpn_toggle();
    assert!(state.outbox.is_empty());
    assert!(state.error.is_some());
}

#[test]
fn a_helper_that_cannot_run_the_mesh_offers_setup_instead_of_the_switch() {
    for code in ["helper_missing", "helper_without_mesh"] {
        let mut state = State::fixture("vpn", "vpn-off").unwrap();
        state.receive(
            &request("POST", "/v1/vpn/up"),
            Err(refusal(409, code, "Run reoclo hosts setup.")),
        );
        assert_eq!(state.error, None, "{code}");
        let mut rt = runtime(state, (1100.0, 760.0));
        assert!(has_key(&rt, "vpn-setup"), "{code}");
        assert!(!has_key(&rt, "vpn-toggle"), "{code}");
        click(&mut rt, "vpn-setup");
        assert_eq!(rt.state.modal.as_deref(), Some("vpn-setup"));
    }
}

#[test]
fn the_helper_status_alone_decides_the_setup_offer() {
    for case in ["vpn-helper-without-mesh", "vpn-helper-missing"] {
        let rt = page(case);
        assert!(has_key(&rt, "vpn-setup"), "{case}");
        assert!(!has_key(&rt, "vpn-toggle"), "{case}");
        let rt = panel(case);
        assert!(has_key(&rt, "panel-vpn-setup"), "{case}");
        assert!(!has_key(&rt, "panel-vpn-toggle"), "{case}");
    }
}

#[test]
fn confirming_the_setup_reuses_the_helper_system_action() {
    let mut rt = page("vpn-helper-without-mesh");
    click(&mut rt, "vpn-setup");
    click(&mut rt, "confirm-action");
    assert_eq!(rt.state.modal, None);
    assert!(
        rt.state
            .notice
            .as_deref()
            .unwrap()
            .contains("Fixture preview")
    );
}

#[test]
fn not_signed_in_offers_sign_in_and_no_switch() {
    let mut state = State::fixture("vpn", "vpn-off").unwrap();
    state.receive(
        &request("POST", "/v1/vpn/up"),
        Err(refusal(409, "not_signed_in", "Sign in first.")),
    );
    let mut rt = runtime(state, (1100.0, 760.0));
    assert!(!has_key(&rt, "vpn-toggle"));
    click(&mut rt, "vpn-sign-in");
    assert_eq!(rt.state.outbox.pop().unwrap().path, "/v1/auth/login");
}

#[test]
fn an_unsupported_platform_is_explained_without_a_switch() {
    let rt = page("vpn-unsupported");
    assert!(has_key(&rt, "vpn-unavailable"));
    assert!(!has_key(&rt, "vpn-toggle"));
}

#[test]
fn an_api_error_stays_beside_a_working_switch() {
    let mut state = State::fixture("vpn", "vpn-off").unwrap();
    state.receive(
        &request("POST", "/v1/vpn/up"),
        Err(refusal(502, "api_error", "Reoclo did not answer.")),
    );
    assert_eq!(state.error, None);
    let rt = runtime(state, (1100.0, 760.0));
    assert!(has_key(&rt, "vpn-toggle"));
    assert!(shows(&rt, "Reoclo did not answer."));
}

#[test]
fn a_later_status_clears_the_refusal() {
    let mut state = State::fixture("vpn", "vpn-off").unwrap();
    state.receive(
        &request("POST", "/v1/vpn/up"),
        Err(refusal(
            409,
            "helper_without_mesh",
            "Run reoclo hosts setup.",
        )),
    );
    assert!(state.vpn_refusal.is_some());
    state.receive(
        &request("GET", "/v1/vpn"),
        Ok(serde_json::from_str::<Value>(STATUS).unwrap()),
    );
    assert!(state.vpn_refusal.is_none());
    assert_eq!(state.model.vpn.as_ref().unwrap().state, VpnState::On);
}

#[test]
fn a_daemon_without_the_routes_hides_the_vpn_and_asks_for_a_newer_cli() {
    let mut state = State::fixture("vpn", "vpn-on").unwrap();
    state.receive(
        &request("GET", "/v1/vpn"),
        Err(refusal(404, "not_found", "No route for GET /v1/vpn")),
    );
    assert!(state.model.vpn_missing);
    assert!(state.model.vpn.is_none());
    assert_eq!(state.error, None);
    let rt = runtime(state, (1100.0, 760.0));
    assert!(shows(&rt, "The VPN needs a newer CLI"));
    assert!(!has_key(&rt, "vpn-toggle"));
}

#[test]
fn the_old_daemon_fixture_leaves_the_panel_without_a_vpn_row() {
    assert!(!has_key(&panel("vpn-old-daemon"), "panel-vpn"));
    assert!(has_key(&panel("vpn-on"), "panel-vpn"));
    assert!(shows(&page("vpn-old-daemon"), "The VPN needs a newer CLI"));
}

#[test]
fn a_vpn_event_from_an_upgraded_daemon_brings_the_vpn_back() {
    let mut state = State::fixture("vpn", "vpn-old-daemon").unwrap();
    state.apply_event("vpn", STATUS);
    assert!(!state.model.vpn_missing);
    assert!(has_key(&runtime(state, (1100.0, 760.0)), "vpn-toggle"));
}

#[test]
fn other_refusals_still_read_as_daemon_errors() {
    let mut state = State::fixture("vpn", "vpn-on").unwrap();
    state.receive(
        &request("POST", "/v1/tunnels/grafana/up"),
        Err(refusal(409, "conflict", "A tunnel already uses that name")),
    );
    assert!(state.error.as_deref().unwrap().contains("conflict"));
    assert!(state.vpn_refusal.is_none());
}

#[test]
fn the_fake_daemon_serves_the_routes_and_the_event() {
    let dir = tempfile::tempdir().unwrap();
    let fake = FakeDaemon::start(dir.path().join("vpn.sock")).unwrap();
    let client = Client::new(fake.path());
    let off: Vpn = client.request("GET", "/v1/vpn", None).unwrap();
    assert_eq!(off.state, VpnState::Off);
    assert!(off.servers.is_empty());

    let mut events = client.events().unwrap();
    fake.wait_for_subscriber(Duration::from_secs(3)).unwrap();
    let on: Vpn = client
        .request("POST", "/v1/vpn/up", Some(&json!({"org": "demo"})))
        .unwrap();
    assert_eq!(on.state, VpnState::On);
    assert_eq!(on.org.as_deref(), Some("demo"));
    assert_eq!(on.servers.len(), 4);
    let event = events.next_event().unwrap().unwrap();
    assert_eq!(event.name, "vpn");
    assert_eq!(serde_json::from_str::<Vpn>(&event.data).unwrap(), on);

    let down: Vpn = client
        .request("POST", "/v1/vpn/down", Some(&json!({})))
        .unwrap();
    assert_eq!(down.state, VpnState::Off);
    assert!(down.servers.is_empty());
    let missing = client
        .request::<Vpn>("POST", "/v1/vpn/up", Some(&json!({})))
        .unwrap_err();
    assert!(missing.to_string().contains("org is required"));
}

fn choose_organization(rt: &mut Runtime<State>, slug: &str) {
    click(rt, "vpn-org-trigger");
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    click(rt, &format!("vpn-org-option-{slug}"));
}

#[test]
fn one_organization_leaves_the_page_without_a_picker() {
    let rt = page("vpn-off");
    assert!(!has_key(&rt, "vpn-organization"));
    assert!(shows(&rt, "Not set"), "the Organization fact stays");
    assert!(!has_key(&page("vpn-on"), "vpn-organization"));
}

#[test]
fn several_organizations_add_a_picker_in_place_of_the_organization_fact() {
    let rt = page("vpn-orgs");
    assert!(has_key(&rt, "vpn-organization"));
    assert!(has_key(&rt, "vpn-org-trigger"));
    assert!(!shows(&rt, "Not set"), "the picker stands in for the fact");
}

#[test]
fn the_switch_joins_the_app_organization_until_another_is_chosen() {
    let mut rt = page("vpn-orgs");
    click(&mut rt, "vpn-toggle");
    assert_eq!(
        rt.state.outbox.pop().unwrap().body,
        Some(json!({"org": "demo"}))
    );
}

#[test]
fn choosing_an_organization_sets_the_one_the_switch_joins() {
    let mut rt = page("vpn-orgs");
    choose_organization(&mut rt, "acme-platform");
    assert_eq!(rt.state.vpn_org, "acme-platform");
    assert_eq!(
        rt.state.org, "demo",
        "the Add tunnel organization is separate"
    );
    click(&mut rt, "vpn-toggle");
    let sent = rt.state.outbox.pop().unwrap();
    assert_eq!(sent.path, "/v1/vpn/up");
    assert_eq!(sent.body, Some(json!({"org": "acme-platform"})));
}

#[test]
fn the_panel_switch_joins_the_chosen_organization_too() {
    let mut state = State::fixture("panel", "vpn-orgs").unwrap();
    state.vpn_org = "staging-lab".into();
    let mut rt = runtime(state, (340.0, 620.0));
    click(&mut rt, "panel-vpn-toggle");
    assert_eq!(
        rt.state.outbox.pop().unwrap().body,
        Some(json!({"org": "staging-lab"}))
    );
}

#[test]
fn a_chosen_organization_that_left_the_list_is_not_sent() {
    let mut state = State::fixture("vpn", "vpn-orgs").unwrap();
    state.vpn_org = "gone".into();
    state.vpn_toggle();
    assert_eq!(
        state.outbox.pop().unwrap().body,
        Some(json!({"org": "demo"}))
    );
}

#[test]
fn the_picker_is_locked_while_the_vpn_is_on_or_connecting() {
    for vpn_state in [VpnState::On, VpnState::Connecting] {
        let mut state = State::fixture("vpn", "vpn-orgs-on").unwrap();
        state.model.vpn.as_mut().unwrap().state = vpn_state;
        let mut rt = runtime(state, (1100.0, 760.0));
        assert!(shows(&rt, "Turn the VPN off to change organization."));
        click(&mut rt, "vpn-org-trigger");
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert!(!has_key(&rt, "vpn-org-option-staging-lab"), "{vpn_state:?}");
        assert_eq!(rt.state.vpn_org, "", "{vpn_state:?}");
    }
}

#[test]
fn the_picker_unlocks_when_the_vpn_goes_off_and_keeps_the_organization_in_use() {
    let mut state = State::fixture("vpn", "vpn-orgs-on").unwrap();
    state.vpn_org = "acme-platform".into();
    state.apply_event(
        "vpn",
        r#"{"state":"off","org":null,"servers":[],"helper":{"installed":true,"mesh":true}}"#,
    );
    let mut rt = runtime(state, (1100.0, 760.0));
    assert!(!shows(&rt, "Turn the VPN off to change organization."));
    choose_organization(&mut rt, "staging-lab");
    assert_eq!(rt.state.vpn_org, "staging-lab");
    click(&mut rt, "vpn-toggle");
    assert_eq!(
        rt.state.outbox.pop().unwrap().body,
        Some(json!({"org": "staging-lab"}))
    );
}

#[test]
fn an_error_retries_in_the_organization_that_failed() {
    let mut state = State::fixture("vpn", "vpn-error").unwrap();
    state.org = "demo".into();
    state.orgs.push(reoclo_desktop::model::Org {
        id: "acme-platform".into(),
        slug: "acme-platform".into(),
        name: "Acme platform team".into(),
    });
    state.model.vpn.as_mut().unwrap().org = Some("acme-platform".into());
    state.vpn_toggle();
    assert_eq!(
        state.outbox.pop().unwrap().body,
        Some(json!({"org": "acme-platform"}))
    );
}

#[test]
fn the_picker_fits_a_narrow_window() {
    let rt = runtime(State::fixture("vpn", "vpn-orgs").unwrap(), (390.0, 844.0));
    assert!(has_key(&rt, "vpn-org-trigger"));
}
