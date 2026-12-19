//! Typed application errors and the serializable error envelope.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable error codes exposed to the frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidInput,
    NotFound,
    Unsupported,
    Io,
    Serialization,
    Analysis,
    Cancelled,
    Internal,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid_input",
            Self::NotFound => "not_found",
            Self::Unsupported => "unsupported",
            Self::Io => "io",
            Self::Serialization => "serialization",
            Self::Analysis => "analysis",
            Self::Cancelled => "cancelled",
            Self::Internal => "internal",
        }
    }
}

/// Application-level error returned by services.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("unsupported operation: {0}")]
    Unsupported(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("analysis failed: {0}")]
    Analysis(String),

    #[error("job cancelled")]
    Cancelled,

    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidInput(_) => ErrorCode::InvalidInput,
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::Unsupported(_) => ErrorCode::Unsupported,
            Self::Io(_) => ErrorCode::Io,
            Self::Serialization(_) => ErrorCode::Serialization,
            Self::Analysis(_) => ErrorCode::Analysis,
            Self::Cancelled => ErrorCode::Cancelled,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }
}

/// Serializable error body returned by Tauri commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl ErrorResponse {
    pub fn from_error(error: &AppError, operation: Option<&str>) -> Self {
        Self {
            code: error.code().as_str().to_string(),
            message: error.to_string(),
            operation: operation.map(str::to_string),
            details: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_are_stable() {
        assert_eq!(
            AppError::InvalidInput("x".into()).code().as_str(),
            "invalid_input"
        );
        assert_eq!(AppError::Cancelled.code().as_str(), "cancelled");
    }

    #[test]
    fn error_response_serializes_code_and_message() {
        let error = AppError::NotFound("driver".into());
        let response = ErrorResponse::from_error(&error, Some("get_driver"));

        let json = serde_json::to_string(&response).unwrap();

        assert!(json.contains("\"code\":\"not_found\""));
        assert!(json.contains("\"operation\":\"get_driver\""));
        assert!(json.contains("driver"));
    }
}
