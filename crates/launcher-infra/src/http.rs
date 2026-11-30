//! Shared HTTP configuration: the one place where the client is built and URLs are vetted.

use std::time::Duration;

use launcher_domain::network::AllowedHosts;
use reqwest::Url;

const USER_AGENT: &str = concat!("Infernales-Launcher/", env!("CARGO_PKG_VERSION"));
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The HTTP client could not be initialised.
#[derive(Debug, thiserror::Error)]
#[error("the HTTP client could not be initialised")]
pub struct ClientError;

/// Builds the HTTP client shared by every adapter.
///
/// # Errors
/// Returns [`ClientError`] when the TLS backend cannot be initialised.
pub fn default_client() -> Result<reqwest::Client, ClientError> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(REQUEST_TIMEOUT)
        .https_only(true)
        .build()
        .map_err(|_| ClientError)
}

/// Why a URL was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UrlError {
    /// The text is not a valid URL.
    #[error("the URL is not valid")]
    Malformed,
    /// The URL does not use HTTPS.
    #[error("only HTTPS URLs are allowed")]
    NotHttps,
    /// The URL points to a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
}

/// Parses `raw` and checks that it is an HTTPS URL on an allowed host.
///
/// # Errors
/// Returns a [`UrlError`] describing why the URL was refused.
pub fn ensure_allowed_url(allowed: &AllowedHosts, raw: &str) -> Result<Url, UrlError> {
    let url = Url::parse(raw).map_err(|_| UrlError::Malformed)?;
    if url.scheme() != "https" {
        return Err(UrlError::NotHttps);
    }
    let host = url.host_str().ok_or(UrlError::Malformed)?;
    if allowed.is_allowed(host) {
        Ok(url)
    } else {
        Err(UrlError::HostNotAllowed {
            host: host.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn official() -> AllowedHosts {
        AllowedHosts::official()
    }

    #[test]
    fn accepts_an_https_url_on_an_allowed_host() {
        let url = ensure_allowed_url(&official(), "https://piston-meta.mojang.com/a.json");
        assert!(url.is_ok());
    }

    #[test]
    fn refuses_plain_http() {
        let result = ensure_allowed_url(&official(), "http://piston-meta.mojang.com/a.json");
        assert_eq!(result, Err(UrlError::NotHttps));
    }

    #[test]
    fn refuses_hosts_that_are_not_on_the_list() {
        let result = ensure_allowed_url(&official(), "https://tracker.example.com/x");
        assert_eq!(
            result,
            Err(UrlError::HostNotAllowed {
                host: "tracker.example.com".to_owned()
            })
        );
    }

    #[test]
    fn is_not_fooled_by_credentials_in_the_url() {
        let result = ensure_allowed_url(&official(), "https://piston-meta.mojang.com@evil.net/x");
        assert_eq!(
            result,
            Err(UrlError::HostNotAllowed {
                host: "evil.net".to_owned()
            })
        );
    }

    #[test]
    fn refuses_text_that_is_not_a_url() {
        assert_eq!(
            ensure_allowed_url(&official(), "not a url"),
            Err(UrlError::Malformed)
        );
    }
}
