use std::error::Error;
use std::fmt;
use std::io;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// Stable error categories used across the AkmaKit backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCategory {
    Network,
    FileSystem,
    Permission,
    Validation,
    Process,
    Cancellation,
    Integrity,
    Internal,
}

/// A typed application error with a stable code and human-readable message.
#[derive(Debug)]
pub struct AppError {
    category: ErrorCategory,
    code: &'static str,
    message: String,
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn new(category: ErrorCategory, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            category,
            code,
            message: message.into(),
            source: None,
        }
    }

    pub fn with_source(mut self, source: impl Error + Send + Sync + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Internal, "internal_error", message)
    }

    pub fn validation(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Validation, code, message)
    }

    pub fn network(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Network, code, message)
    }

    pub fn filesystem(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::FileSystem, code, message)
    }

    pub fn permission(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Permission, code, message)
    }

    pub fn process(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Process, code, message)
    }

    pub fn cancellation(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Cancellation, "cancelled", message)
    }

    pub fn integrity(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Integrity, code, message)
    }

    pub fn category(&self) -> ErrorCategory {
        self.category
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn with_context(mut self, context: impl AsRef<str>) -> Self {
        let context = context.as_ref().trim();
        if !context.is_empty() {
            self.message = format!("{context}: {}", self.message);
        }
        self
    }

    /// Map an I/O error to a category without losing its cause.
    pub fn from_io(context: impl AsRef<str>, error: io::Error) -> Self {
        let context = context.as_ref();
        let kind = error.kind();
        let (category, code) = match kind {
            io::ErrorKind::PermissionDenied => (ErrorCategory::Permission, "permission_denied"),
            io::ErrorKind::NotFound => (ErrorCategory::FileSystem, "not_found"),
            io::ErrorKind::AlreadyExists => (ErrorCategory::FileSystem, "already_exists"),
            io::ErrorKind::InvalidInput | io::ErrorKind::InvalidData => {
                (ErrorCategory::Validation, "invalid_input")
            }
            _ => (ErrorCategory::FileSystem, "io_error"),
        };
        let message = if context.is_empty() {
            error.to_string()
        } else {
            format!("{context}: {error}")
        };
        Self::new(category, code, message).with_source(error)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        Self::from_io("Filesystem operation failed", error)
    }
}

impl From<reqwest::Error> for AppError {
    fn from(error: reqwest::Error) -> Self {
        // Remove the URL before using the error in a message or as a cause.
        // URLs can contain credentials or query tokens.
        let safe = error.without_url();
        let (code, message) = if safe.is_timeout() {
            ("network_timeout", "Network request timed out.".to_string())
        } else if safe.is_connect() {
            (
                "network_connect",
                "Could not connect to the download server.".to_string(),
            )
        } else if safe.is_body() {
            (
                "network_body",
                "The download stream was interrupted.".to_string(),
            )
        } else if let Some(status) = safe.status() {
            (
                "http_status_error",
                format!("The download server returned HTTP {}.", status.as_u16()),
            )
        } else {
            ("network_error", "Network request failed.".to_string())
        };
        Self::new(ErrorCategory::Network, code, message).with_source(safe)
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("AppError", 3)?;
        state.serialize_field("category", &self.category)?;
        state.serialize_field("code", &self.code)?;
        state.serialize_field("message", &self.message)?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;
    use std::io;

    use super::{AppError, ErrorCategory};

    #[test]
    fn maps_io_errors_to_categories() {
        let permission = AppError::from_io(
            "Could not read file",
            io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
        );
        assert_eq!(permission.category(), ErrorCategory::Permission);
        assert_eq!(permission.code(), "permission_denied");
        assert!(permission.message().contains("Could not read file"));
        assert!(permission.source().is_some());

        let missing = AppError::from(io::Error::new(io::ErrorKind::NotFound, "missing"));
        assert_eq!(missing.category(), ErrorCategory::FileSystem);
        assert_eq!(missing.code(), "not_found");

        let exists = AppError::from(io::Error::new(io::ErrorKind::AlreadyExists, "exists"));
        assert_eq!(exists.category(), ErrorCategory::FileSystem);
        assert_eq!(exists.code(), "already_exists");
    }

    #[test]
    fn constructors_use_expected_categories() {
        assert_eq!(
            AppError::validation("invalid", "bad input").category(),
            ErrorCategory::Validation
        );
        assert_eq!(
            AppError::network("network_error", "offline").category(),
            ErrorCategory::Network
        );
        assert_eq!(
            AppError::process("process_failed", "exit").category(),
            ErrorCategory::Process
        );
        assert_eq!(
            AppError::cancellation("stopped").category(),
            ErrorCategory::Cancellation
        );
        assert_eq!(
            AppError::integrity("checksum_mismatch", "bad hash").category(),
            ErrorCategory::Integrity
        );
        assert_eq!(
            AppError::internal("bug").category(),
            ErrorCategory::Internal
        );
    }

    #[test]
    fn serializes_for_ipc_without_internal_source() {
        let error = AppError::validation("invalid_manifest", "Manifest is invalid")
            .with_source(io::Error::new(io::ErrorKind::InvalidData, "secret detail"));
        let value = serde_json::to_value(&error).expect("error should serialize");

        assert_eq!(value["category"], "validation");
        assert_eq!(value["code"], "invalid_manifest");
        assert_eq!(value["message"], "Manifest is invalid");
        assert!(value.get("source").is_none());
        assert!(!value.to_string().contains("secret detail"));
        assert_eq!(error.to_string(), "Manifest is invalid");
    }

    #[test]
    fn adds_context_once() {
        let error = AppError::internal("broken").with_context("Detection");
        assert_eq!(error.message(), "Detection: broken");
    }
}
