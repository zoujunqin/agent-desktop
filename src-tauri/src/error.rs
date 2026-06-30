use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("network error: {0}")]
    Network(String),

    #[error("auth failed: {0}")]
    Auth(String),

    #[error("stream interrupted")]
    StreamInterrupted,

    #[error("secrets: {0}")]
    Secrets(String),

    #[error("config: {0}")]
    Config(String),

    #[error("internal: {0}")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("AppError", 2)?;
        let kind = match self {
            AppError::Network(_) => "network",
            AppError::Auth(_) => "auth",
            AppError::StreamInterrupted => "stream_interrupted",
            AppError::Secrets(_) => "secrets",
            AppError::Config(_) => "config",
            AppError::Internal(_) => "internal",
        };
        s.serialize_field("kind", kind)?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

/// Mask a sensitive value for logging. Replaces middle of the string with
/// `***`. If the value is shorter than 8 chars, fully replaces with `***`.
pub fn redact(value: &str) -> String {
    if value.len() < 8 {
        "***".to_string()
    } else {
        let prefix = &value[..2];
        let suffix = &value[value.len() - 2..];
        format!("{prefix}***{suffix}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_short() {
        assert_eq!(redact("ab"), "***");
    }

    #[test]
    fn redact_long() {
        assert_eq!(redact("supersecret123"), "su***23");
    }

    #[test]
    fn app_error_serializes_kind_and_message() {
        let e = AppError::Auth("bad password".to_string());
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["kind"], "auth");
        assert_eq!(json["message"], "auth failed: bad password");
    }
}
