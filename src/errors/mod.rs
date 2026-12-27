use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Token not found — run `auth login` first")]
    NotAuthenticated,

    #[error("Token refresh failed: {0}")]
    TokenRefresh(String),

    #[error("Google API error ({status}): {message}")]
    GoogleApi { status: u16, message: String },

    #[error("Google API rate limit exceeded — try again in a few seconds")]
    RateLimited,

    #[error("Request timed out after {0} seconds")]
    Timeout(u64),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("No GA4 property selected — run `properties select` first")]
    NoPropertySelected,

    #[error("No Search Console property selected")]
    NoSearchConsolePropertySelected,

    #[error("Invalid date format '{0}' — expected YYYY-MM-DD")]
    InvalidDate(String),

    #[error("No complete data since {0} yet — Google publishes it with up to three days delay")]
    NoDataYet(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

/// Turn "no Search Console property selected" into `None`, for reports that are
/// one part of a larger run. Every other error stays an error.
pub fn without_search_console<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Err(AppError::NoSearchConsolePropertySelected) => Ok(None),
        other => other.map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_missing_search_console_property_is_optional() {
        assert_eq!(without_search_console(Ok(1)).unwrap(), Some(1));
        assert!(matches!(
            without_search_console::<()>(Err(AppError::NoSearchConsolePropertySelected)),
            Ok(None)
        ));
        assert!(without_search_console::<()>(Err(AppError::NoPropertySelected)).is_err());
        assert!(without_search_console::<()>(Err(AppError::RateLimited)).is_err());
    }
}
