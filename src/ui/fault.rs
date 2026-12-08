use crate::control::Error;

#[derive(Clone, Debug)]
pub enum Fault {
    Offline(String),
    /// The daemon has no session for the profile. `code` is the daemon's, for routes that act on it.
    SignedOut {
        code: String,
        message: String,
    },
    /// The daemon may have acted, but no reply came back.
    Lost(String),
    /// The daemon refused with a code, which only some routes act on. Anywhere else it reads as `Error(text)`.
    Refused {
        status: u16,
        code: String,
        message: String,
        text: String,
    },
    Error(String),
}

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        let message = error.to_string();
        match error {
            Error::Io(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                ) =>
            {
                Self::Offline(message)
            }
            Error::Io(_) | Error::Protocol(_) => Self::Lost(message),
            Error::Api {
                status: 401, code, ..
            } => Self::SignedOut { code, message },
            Error::Api {
                state: Some(state),
                code,
                ..
            } if state == "needs_sign_in" => Self::SignedOut { code, message },
            Error::Api {
                status,
                code,
                message: detail,
                ..
            } => Self::Refused {
                status,
                code,
                message: detail,
                text: message,
            },
            _ => Self::Error(message),
        }
    }
}
