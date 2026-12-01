//! The smallest HTTP surface the adapters need: one `GET` whose body is read in chunks.
//!
//! It is a seam for tests: the real client only speaks HTTPS, so a local fake server cannot be
//! used without weakening it. Adapters check every URL against the allowed hosts **before**
//! handing it to a transport, so the fake transport exercises the same security checks.

use std::future::Future;
use std::time::Duration;

use launcher_domain::network::AllowedHosts;
use reqwest::Url;
use reqwest::header::{HeaderName, RETRY_AFTER};

/// Seconds until a rate limit resets, as Modrinth sends them with a `429`.
const RATELIMIT_RESET: HeaderName = HeaderName::from_static("x-ratelimit-reset");

use crate::http::{UrlError, ensure_allowed_url};

/// HTTP status of a successful response.
pub const STATUS_OK: u16 = 200;

/// Sends `GET` requests.
pub trait HttpTransport: Sync {
    /// The body of a response.
    type Body: ResponseBody;

    /// Sends a `GET` request to `url`, which the caller has already vetted.
    ///
    /// Responses with an error status are returned, not turned into errors: callers decide
    /// what each status means.
    ///
    /// # Errors
    /// Returns a [`TransportError`] when no response could be obtained.
    fn get(
        &self,
        url: &Url,
    ) -> impl Future<Output = Result<HttpResponse<Self::Body>, TransportError>> + Send;
}

/// The body of a response, read one chunk at a time so it never has to fit in memory.
pub trait ResponseBody: Send {
    /// Replaces the content of `chunk` with the next piece of the body.
    ///
    /// Returns `false`, leaving `chunk` empty, once the body is complete.
    ///
    /// # Errors
    /// Returns [`TransportError::Interrupted`] when the connection breaks before the end.
    fn next_chunk(
        &mut self,
        chunk: &mut Vec<u8>,
    ) -> impl Future<Output = Result<bool, TransportError>> + Send;
}

/// A response: its status, the server's request to wait, and the body.
#[derive(Debug)]
pub struct HttpResponse<B> {
    /// HTTP status code.
    pub status: u16,
    /// How long the server asked to wait (`Retry-After` in seconds), if it said so.
    pub retry_after: Option<Duration>,
    /// The body, not read yet.
    pub body: B,
}

/// Why a transport could not complete a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransportError {
    /// The server could not be reached (offline, DNS, TLS, timeout).
    #[error("the server could not be reached")]
    Unreachable,
    /// The connection broke while the body was being read.
    #[error("the connection was interrupted")]
    Interrupted,
    /// The server redirected to a URL that is not allowed, or redirected too many times.
    #[error("the server redirected to a URL that is not allowed")]
    RedirectRefused,
}

/// [`HttpTransport`] backed by the shared `reqwest` client.
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// Wraps a client built by [`crate::http::client_for`].
    #[must_use]
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl HttpTransport for ReqwestTransport {
    type Body = ReqwestBody;

    async fn get(&self, url: &Url) -> Result<HttpResponse<ReqwestBody>, TransportError> {
        let response = self.client.get(url.clone()).send().await.map_err(|error| {
            if error.is_redirect() {
                TransportError::RedirectRefused
            } else {
                TransportError::Unreachable
            }
        })?;
        Ok(HttpResponse {
            status: response.status().as_u16(),
            retry_after: retry_after(response.headers()),
            body: ReqwestBody(response),
        })
    }
}

/// How long the server asks to wait: `Retry-After` when it is a number of seconds (the date
/// form is ignored), else `X-Ratelimit-Reset`, the seconds Modrinth says are left until its
/// limit resets.
fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let seconds = |name| headers.get(name)?.to_str().ok()?.trim().parse().ok();
    seconds(RETRY_AFTER)
        .or_else(|| seconds(RATELIMIT_RESET))
        .map(Duration::from_secs)
}

/// The body of a `reqwest` response.
#[derive(Debug)]
pub struct ReqwestBody(reqwest::Response);

impl ResponseBody for ReqwestBody {
    async fn next_chunk(&mut self, chunk: &mut Vec<u8>) -> Result<bool, TransportError> {
        chunk.clear();
        match self.0.chunk().await {
            Ok(Some(bytes)) => {
                chunk.extend_from_slice(&bytes);
                Ok(true)
            }
            Ok(None) => Ok(false),
            Err(_) => Err(TransportError::Interrupted),
        }
    }
}

/// Why a small file could not be fetched into memory.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FetchError {
    /// The URL was refused before any request was made.
    #[error(transparent)]
    Refused(#[from] UrlError),
    /// No complete response could be obtained.
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// The server answered with an error status.
    #[error("the server answered with status {0}")]
    Status(u16),
    /// The body is larger than the caller accepts.
    #[error("the response is larger than expected")]
    TooLarge,
}

/// Fetches a small document (a manifest, an index, a checksum) into memory.
///
/// The URL is checked against `allowed` first. The body is refused as soon as it grows past
/// `limit` bytes, so a hostile server cannot make the launcher use unbounded memory.
///
/// # Errors
/// Returns a [`FetchError`] describing why the document could not be obtained.
pub async fn fetch_to_memory<T: HttpTransport>(
    transport: &T,
    allowed: &AllowedHosts,
    raw_url: &str,
    limit: usize,
) -> Result<Vec<u8>, FetchError> {
    let url = ensure_allowed_url(allowed, raw_url)?;
    let mut response = transport.get(&url).await?;
    if response.status != STATUS_OK {
        return Err(FetchError::Status(response.status));
    }
    let mut body = Vec::new();
    let mut chunk = Vec::new();
    while response.body.next_chunk(&mut chunk).await? {
        if body.len() + chunk.len() > limit {
            return Err(FetchError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use reqwest::header::{HeaderMap, HeaderValue};

    use super::*;
    use crate::testing::{FakeReply, FakeTransport, pattern_byte};

    const URL: &str = "https://piston-meta.mojang.com/a.json";

    fn official() -> AllowedHosts {
        AllowedHosts::official()
    }

    #[tokio::test]
    async fn fetches_a_body_that_arrives_in_several_chunks() {
        let transport = FakeTransport::new().serve(URL, b"0123456789abcdef");

        let body = fetch_to_memory(&transport, &official(), URL, 1024).await;

        assert_eq!(body.unwrap(), b"0123456789abcdef");
    }

    #[tokio::test]
    async fn fetches_a_body_larger_than_one_chunk() {
        let transport = FakeTransport::new().reply(URL, FakeReply::generated(200_000));

        let body = fetch_to_memory(&transport, &official(), URL, 200_000).await;

        let expected: Vec<u8> = (0..200_000).map(pattern_byte).collect();
        assert_eq!(body.unwrap(), expected);
    }

    #[tokio::test]
    async fn refuses_a_host_that_is_not_allowed_without_sending_anything() {
        let transport = FakeTransport::new().serve("https://evil.example/a", b"x");

        let result = fetch_to_memory(&transport, &official(), "https://evil.example/a", 8).await;

        assert!(matches!(
            result,
            Err(FetchError::Refused(UrlError::HostNotAllowed { .. }))
        ));
        assert_eq!(transport.requests(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn refuses_plain_http_without_sending_anything() {
        let transport = FakeTransport::new();

        let raw = "http://piston-meta.mojang.com/a";

        let result = fetch_to_memory(&transport, &official(), raw, 8).await;

        assert_eq!(result, Err(FetchError::Refused(UrlError::NotHttps)));
        assert_eq!(transport.requests(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn reports_an_error_status() {
        let transport = FakeTransport::new();

        let result = fetch_to_memory(&transport, &official(), URL, 8).await;

        assert_eq!(result, Err(FetchError::Status(404)));
    }

    #[tokio::test]
    async fn reports_a_server_that_cannot_be_reached() {
        let transport =
            FakeTransport::new().reply(URL, FakeReply::Fail(TransportError::Unreachable));

        let result = fetch_to_memory(&transport, &official(), URL, 8).await;

        assert_eq!(
            result,
            Err(FetchError::Transport(TransportError::Unreachable))
        );
    }

    #[tokio::test]
    async fn stops_reading_a_body_larger_than_the_limit() {
        let transport = FakeTransport::new().serve(URL, &[7; 100]);

        let result = fetch_to_memory(&transport, &official(), URL, 50).await;

        assert_eq!(result, Err(FetchError::TooLarge));
    }

    #[tokio::test]
    async fn reports_a_connection_cut_in_the_middle_of_the_body() {
        let transport = FakeTransport::new().reply(URL, FakeReply::cut_after(b"0123456789"));

        let result = fetch_to_memory(&transport, &official(), URL, 1024).await;

        assert_eq!(
            result,
            Err(FetchError::Transport(TransportError::Interrupted))
        );
    }

    #[test]
    fn reads_retry_after_in_seconds_and_ignores_dates() {
        let mut headers = HeaderMap::new();
        headers.insert(RETRY_AFTER, HeaderValue::from_static("7"));
        assert_eq!(retry_after(&headers), Some(Duration::from_secs(7)));

        headers.insert(
            RETRY_AFTER,
            HeaderValue::from_static("Wed, 21 Oct 2026 07:28:00 GMT"),
        );
        assert_eq!(retry_after(&headers), None);
        assert_eq!(retry_after(&HeaderMap::new()), None);
    }

    #[test]
    fn falls_back_to_the_rate_limit_reset_of_modrinth() {
        let mut headers = HeaderMap::new();
        headers.insert("x-ratelimit-reset", HeaderValue::from_static("12"));
        assert_eq!(retry_after(&headers), Some(Duration::from_secs(12)));

        headers.insert(RETRY_AFTER, HeaderValue::from_static("3"));
        assert_eq!(retry_after(&headers), Some(Duration::from_secs(3)));
    }
}
