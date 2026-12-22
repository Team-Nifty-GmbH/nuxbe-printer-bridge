use std::fmt;

use reqwest::StatusCode;

/// Custom error type for the print spooler application
#[derive(Debug)]
pub enum SpoolerError {
    /// HTTP/API communication errors
    Api(String),
    /// Unsuccessful HTTP status with the response body
    Status(StatusCode, String),
    /// Network/request errors
    Network(reqwest::Error),
    /// JSON serialization/deserialization errors
    Json(serde_json::Error),
    /// File I/O errors
    Io(std::io::Error),
}

impl fmt::Display for SpoolerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpoolerError::Api(msg) => write!(f, "API error: {}", msg),
            SpoolerError::Status(status, body) => write!(f, "API error: {} - {}", status, body),
            SpoolerError::Network(e) => write!(f, "Network error: {}", e),
            SpoolerError::Json(e) => write!(f, "JSON error: {}", e),
            SpoolerError::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl SpoolerError {
    /// Whether the API refused the request for good, so sending it again is pointless.
    pub fn is_rejected(&self) -> bool {
        matches!(
            self,
            SpoolerError::Status(StatusCode::NOT_FOUND | StatusCode::UNPROCESSABLE_ENTITY, _)
        )
    }
}

impl std::error::Error for SpoolerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SpoolerError::Network(e) => Some(e),
            SpoolerError::Json(e) => Some(e),
            SpoolerError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for SpoolerError {
    fn from(err: reqwest::Error) -> Self {
        SpoolerError::Network(err)
    }
}

impl From<serde_json::Error> for SpoolerError {
    fn from(err: serde_json::Error) -> Self {
        SpoolerError::Json(err)
    }
}

impl From<std::io::Error> for SpoolerError {
    fn from(err: std::io::Error) -> Self {
        SpoolerError::Io(err)
    }
}

impl From<String> for SpoolerError {
    fn from(msg: String) -> Self {
        SpoolerError::Api(msg)
    }
}

impl From<&str> for SpoolerError {
    fn from(msg: &str) -> Self {
        SpoolerError::Api(msg.to_string())
    }
}

/// Result type alias for spooler operations
pub type SpoolerResult<T> = Result<T, SpoolerError>;
