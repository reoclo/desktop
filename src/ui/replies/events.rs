use super::*;

impl State {
    /// A daemon event arrived on the event stream.
    pub fn apply_event(&mut self, name: &str, data: &str) {
        if let Err(error) = self.model.apply(name, data) {
            self.error = Some(format!("Invalid daemon event: {error}"));
        }
        match name {
            "auth" => match self.model.auth.status.as_str() {
                "success" => {
                    self.pin_profile(self.model.auth.profile.clone());
                    self.phase = ViewState::Loaded;
                    self.error = None;
                    self.model.status.signed_in = Some(true);
                    self.link_signed_in();
                    self.login_approved();
                }
                "pending" => {
                    self.phase = ViewState::SignedOut;
                    self.login_code_arrived();
                }
                "failed" => {
                    self.phase = ViewState::SignedOut;
                    self.error = self.model.auth.message.clone();
                    self.link = None;
                    self.login_refused();
                }
                _ => {}
            },
            "tunnel" => self.link_check_tunnel(),
            "vpn" => self.vpn_refusal = None,
            _ => {}
        }
        self.sync_tray();
    }
}
