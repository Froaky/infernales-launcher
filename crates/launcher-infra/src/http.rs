//! Shared HTTP configuration: the one place where the client is built and URLs are vetted.

use std::time::Duration;

use launcher_domain::network::AllowedHosts;
use reqwest::Url;
use reqwest::redirect::Policy;

/// Modrinth asks every client to say what it is and where its public repository is, with no
/// personal data. The same line goes to every host: it names the program, not the player.
const USER_AGENT: &str = concat!(
    "infernales-launcher/",
    env!("CARGO_PKG_VERSION"),
    " (github.com/Froaky/infernales-launcher)"
);
/// Longest wait for a connection to open.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest wait between two pieces of a response. There is no limit on the whole request,
/// because a large file on a slow connection may take minutes and still be progressing.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Most redirects followed for one request. CDNs use one or two; more is suspicious.
pub const MAX_REDIRECTS: usize = 5;

/// The HTTP client could not be initialised.
#[derive(Debug, thiserror::Error)]
#[error("the HTTP client could not be initialised")]
pub struct ClientError;

/// Builds the HTTP client shared by every adapter, allowing the official hosts.
///
/// # Errors
/// Returns [`ClientError`] when the TLS backend cannot be initialised.
pub fn default_client() -> Result<reqwest::Client, ClientError> {
    client_for(&AllowedHosts::official())
}

/// Builds the HTTP client shared by every adapter.
///
/// Every redirect is checked against `allowed` before it is followed: an allowed host must
/// not be able to send the launcher to a host that is not on the list.
///
/// # Errors
/// Returns [`ClientError`] when the TLS backend cannot be initialised.
pub fn client_for(allowed: &AllowedHosts) -> Result<reqwest::Client, ClientError> {
    let allowed = allowed.clone();
    let redirects = Policy::custom(move |attempt| {
        match check_redirect(&allowed, attempt.url(), attempt.previous().len()) {
            Ok(()) => attempt.follow(),
            Err(error) => attempt.error(error),
        }
    });
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .https_only(true)
        .redirect(redirects)
        .build()
        .map_err(|_| ClientError)
}

/// Why a redirect was not followed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RedirectError {
    /// The chain is longer than [`MAX_REDIRECTS`].
    #[error("too many redirects")]
    TooMany,
    /// The redirect points to a URL that is not allowed.
    #[error(transparent)]
    Refused(#[from] UrlError),
}

/// Decides whether a redirect to `target` may be followed.
///
/// `visited` is the number of URLs requested so far in the chain, the original one included,
/// which is what `reqwest` reports as the previous URLs of a redirect attempt.
///
/// # Errors
/// Returns a [`RedirectError`] when the chain is too long or `target` is not allowed.
pub fn check_redirect(
    allowed: &AllowedHosts,
    target: &Url,
    visited: usize,
) -> Result<(), RedirectError> {
    if visited > MAX_REDIRECTS {
        return Err(RedirectError::TooMany);
    }
    ensure_allowed(allowed, target)?;
    Ok(())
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
    ensure_allowed(allowed, &url)?;
    Ok(url)
}

/// Checks that an already parsed `url` is HTTPS on an allowed host.
fn ensure_allowed(allowed: &AllowedHosts, url: &Url) -> Result<(), UrlError> {
    if url.scheme() != "https" {
        return Err(UrlError::NotHttps);
    }
    let host = url.host_str().ok_or(UrlError::Malformed)?;
    if allowed.is_allowed(host) {
        Ok(())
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

    fn url(raw: &str) -> Url {
        Url::parse(raw).unwrap()
    }

    #[test]
    fn follows_a_redirect_to_an_allowed_https_host() {
        let target = url("https://piston-data.mojang.com/v1/objects/a/client.jar");
        assert_eq!(check_redirect(&official(), &target, 1), Ok(()));
    }

    #[test]
    fn refuses_a_redirect_to_a_host_that_is_not_on_the_list() {
        let target = url("https://mirror.example.com/client.jar");
        assert_eq!(
            check_redirect(&official(), &target, 1),
            Err(RedirectError::Refused(UrlError::HostNotAllowed {
                host: "mirror.example.com".to_owned()
            }))
        );
    }

    #[test]
    fn refuses_a_redirect_that_downgrades_to_plain_http() {
        let target = url("http://piston-data.mojang.com/client.jar");
        assert_eq!(
            check_redirect(&official(), &target, 1),
            Err(RedirectError::Refused(UrlError::NotHttps))
        );
    }

    #[test]
    fn follows_at_most_five_redirects() {
        let target = url("https://piston-data.mojang.com/client.jar");
        assert_eq!(check_redirect(&official(), &target, MAX_REDIRECTS), Ok(()));
        assert_eq!(
            check_redirect(&official(), &target, MAX_REDIRECTS + 1),
            Err(RedirectError::TooMany)
        );
    }

    #[test]
    fn the_user_agent_names_the_program_and_its_repository_and_nothing_personal() {
        assert!(USER_AGENT.starts_with("infernales-launcher/"));
        assert!(USER_AGENT.ends_with("(github.com/Froaky/infernales-launcher)"));
        assert!(!USER_AGENT.contains('@'), "no e-mail address");
    }

    #[test]
    fn builds_the_client_with_the_redirect_policy() {
        assert!(client_for(&official()).is_ok());
    }

    #[test]
    fn refuses_text_that_is_not_a_url() {
        assert_eq!(
            ensure_allowed_url(&official(), "not a url"),
            Err(UrlError::Malformed)
        );
    }
}
