use serde::{Deserialize, Serialize};
use std::fmt;

/// Structured error detail inside Ignav's JSON error envelope:
/// `{"error": {"type", "code", "message", "field"}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorDetail {
    /// High-level error category (for example `"invalid_request"`, `"auth_error"`,
    /// `"billing_error"`, `"not_found"`, or `"upstream_error"`).
    #[serde(rename = "type")]
    pub error_type: String,
    /// Machine-readable error code (for example `"invalid_airport_code"`,
    /// `"itinerary_not_found"`, `"unable_to_complete_request"`, or
    /// `"monthly_spend_limit_reached"`).
    pub code: String,
    /// Human-readable error explanation.
    pub message: String,
    /// Request field associated with the error, when applicable.
    #[serde(default)]
    pub field: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorEnvelope {
    pub error: ApiErrorDetail,
}

/// Error returned by [`crate::IgnavClient`] operations.
#[derive(Debug)]
pub enum IgnavError {
    /// API key was missing or empty (for example when `IGNAV_API_KEY` is unset).
    MissingApiKey,
    /// Non-2xx response returned by the Ignav API.
    ///
    /// When the response body matches Ignav's error envelope, `error_type`, `code`,
    /// `message`, and `field` are populated directly from it.
    Api {
        /// HTTP status code (such as `400`, `401`, `402`, `403`, `404`, `424`, `429`, `503`).
        status: u16,
        /// High-level error category from `error.type`, when available.
        error_type: Option<String>,
        /// Machine-readable code from `error.code`, when available.
        code: Option<String>,
        /// Human-readable error message.
        message: String,
        /// Offending request field from `error.field`, when applicable.
        field: Option<String>,
    },
    /// Network, TLS, timeout, or connection error before receiving a response.
    Transport(String),
    /// Failed to serialize a request body or deserialize a JSON response.
    Serialization(serde_json::Error),
}

impl IgnavError {
    pub(crate) fn from_http_response(status: u16, body: &str) -> Self {
        if let Ok(envelope) = serde_json::from_str::<ErrorEnvelope>(body) {
            return Self::Api {
                status,
                error_type: Some(envelope.error.error_type),
                code: Some(envelope.error.code),
                message: envelope.error.message,
                field: envelope.error.field,
            };
        }

        let trimmed = body.trim();
        let message = if trimmed.is_empty() {
            format!("HTTP {status}")
        } else {
            trimmed.to_owned()
        };

        Self::Api {
            status,
            error_type: None,
            code: None,
            message,
            field: None,
        }
    }

    /// HTTP status code for API errors, or `None` for local/transport errors.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Machine-readable Ignav error code (`error.code`), when present.
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Api { code, .. } => code.as_deref(),
            _ => None,
        }
    }

    /// High-level Ignav error category (`error.type`), when present.
    pub fn error_type(&self) -> Option<&str> {
        match self {
            Self::Api { error_type, .. } => error_type.as_deref(),
            _ => None,
        }
    }

    /// Offending request field (`error.field`), when present.
    pub fn field(&self) -> Option<&str> {
        match self {
            Self::Api { field, .. } => field.as_deref(),
            _ => None,
        }
    }

    /// Returns `true` when retrying the same request with backoff is appropriate.
    ///
    /// Follows Ignav's error guidance:
    /// - `424` with `unable_to_complete_request` and `503` (`billing_period_unavailable`) are retryable.
    /// - `424` with `unsupported_search` is **not** retryable (adjust dates or criteria).
    /// - `429` (`monthly_spend_limit_reached`) is **not** retryable until the spending cap or billing cycle changes.
    /// - `400`, `401`, `402`, `403`, and `404` are **not** retryable.
    /// - Transient transport errors are retryable.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Transport(_) => true,
            Self::Api { status, code, .. } => match *status {
                424 => code.as_deref() == Some("unable_to_complete_request"),
                503 => true,
                _ => false,
            },
            Self::MissingApiKey | Self::Serialization(_) => false,
        }
    }
}

impl fmt::Display for IgnavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingApiKey => write!(
                f,
                "missing Ignav API key (pass a non-empty key or set IGNAV_API_KEY)"
            ),
            Self::Api {
                status,
                error_type,
                code,
                message,
                field,
            } => {
                write!(f, "ignav API error (HTTP {status}")?;
                if let Some(t) = error_type {
                    write!(f, ", {t}")?;
                }
                if let Some(c) = code {
                    write!(f, "/{c}")?;
                }
                if let Some(fld) = field {
                    write!(f, ", field={fld}")?;
                }
                write!(f, "): {message}")
            }
            Self::Transport(msg) => write!(f, "ignav transport error: {msg}"),
            Self::Serialization(err) => write!(f, "ignav JSON error: {err}"),
        }
    }
}

impl std::error::Error for IgnavError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialization(err) => Some(err),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for IgnavError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err)
    }
}
