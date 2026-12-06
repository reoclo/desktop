use super::State;
use crate::{connection::backoff, control::segment};
use serde_json::{Value, json};

/// A request path without its query.
pub(super) fn route(path: &str) -> &str {
    path.split_once('?').map_or(path, |(route, _)| route)
}

impl State {
    /// Keeps the first profile the daemon names, and the one a sign-in finishes under when it
    /// named none. The daemon's active profile can change under the app, so a later report
    /// never moves the pin.
    pub(super) fn pin_profile(&mut self, reported: Option<String>) {
        if self.profile.is_none() {
            self.profile = reported.filter(|profile| !profile.is_empty());
        }
    }

    /// `path` asking for the pinned profile exactly. Without a pin it is `path`, which the
    /// daemon answers from its active profile.
    pub(super) fn profiled(&self, path: &str) -> String {
        match &self.profile {
            Some(profile) => format!("{path}?profile={}", segment(profile)),
            None => path.into(),
        }
    }

    /// `body` naming the pinned profile.
    pub(super) fn with_profile(&self, mut body: Value) -> Value {
        if let (Some(profile), Some(fields)) = (&self.profile, body.as_object_mut()) {
            fields.insert("profile".into(), json!(profile));
        }
        body
    }

    /// The body of a sign-in: the pinned profile, so signing in repairs the profile the app uses.
    pub(super) fn login_body(&self) -> Option<Value> {
        self.profile.as_ref().map(|_| self.with_profile(json!({})))
    }

    pub(super) fn sign_in(&mut self) {
        self.request("POST", "/v1/auth/login", self.login_body());
    }

    /// The VPN status and the organizations of the pinned profile. Both load without clearing a
    /// message on screen, and the main window asks for both windows.
    pub(super) fn fetch_profile_data(&mut self) {
        if self.panel {
            return;
        }
        let vpn = self.profiled("/v1/vpn");
        self.dispatch("GET", &vpn, None);
        self.fetch_orgs();
    }

    /// The list stays on screen while the daemon answers.
    pub(super) fn fetch_orgs(&mut self) {
        let orgs = self.profiled("/v1/orgs");
        self.dispatch("GET", &orgs, None);
    }

    /// The organization list did not load. Asks again after a growing wait, once at a time.
    pub(super) fn orgs_failed(&mut self) {
        if self.panel || self.orgs_retry_scheduled {
            return;
        }
        let wait = backoff(self.orgs_retries);
        self.orgs_retries = self.orgs_retries.saturating_add(1);
        self.orgs_retry_scheduled = true;
        if let Some(window) = self.window_handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(wait);
                window.update(|s, _| s.retry_orgs());
            });
        }
    }

    pub fn retry_orgs(&mut self) {
        self.orgs_retry_scheduled = false;
        self.fetch_orgs();
    }
}
