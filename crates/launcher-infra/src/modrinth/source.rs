//! The adapter: requests, rate-limit handling and the conversion of answers.

use std::sync::Arc;
use std::time::Duration;

use launcher_app::ports::{Clock, ModSource, ModSourceError, Sleeper};
use launcher_domain::mods::search::{ModSearch, ModSearchPage};
use launcher_domain::mods::{ModProject, ModTarget, ModVersion, ModVersionId, ProjectId};
use launcher_domain::network::AllowedHosts;
use reqwest::Url;
use serde::de::DeserializeOwned;

use super::cache::ResponseCache;
use super::dto::{ProjectDto, SearchDto, VersionDto};
use super::request::{json_list, project_versions_url, search_url, url};
use crate::http::{UrlError, ensure_allowed_url};
use crate::time::{SystemClock, TokioSleeper};
use crate::transport::{HttpTransport, ReqwestTransport, ResponseBody, STATUS_OK, TransportError};

/// Largest answer read into memory. A page of 50 search hits or the versions of a very busy
/// project are a few hundred KB; this is far above that and far below anything harmful.
const ANSWER_LIMIT: usize = 8 * 1024 * 1024;
/// How long to wait on a `429` that does not say how long.
const DEFAULT_WAIT: Duration = Duration::from_secs(5);
/// The longest wait on a `429`. A longer one is reported to the player instead of waited for.
pub(super) const MAX_WAIT: Duration = Duration::from_secs(15);
/// Retries after a `429`.
const MAX_RETRIES: usize = 2;
const NOT_FOUND: u16 = 404;
const TOO_MANY_REQUESTS: u16 = 429;
/// Most identifiers one batch request names, so its address stays short.
const MAX_BATCH: usize = 50;

/// Reads mods from Modrinth.
pub struct ModrinthSource<T = ReqwestTransport, S = TokioSleeper, C = SystemClock> {
    transport: T,
    allowed: AllowedHosts,
    sleeper: S,
    clock: C,
    cache: ResponseCache,
}

impl ModrinthSource {
    /// The adapter with the shared HTTP client, the real timer and the real clock.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts) -> Self {
        Self::with_parts(
            ReqwestTransport::new(client),
            allowed,
            TokioSleeper,
            SystemClock::new(),
        )
    }
}

impl<T: HttpTransport, S: Sleeper, C: Clock> ModrinthSource<T, S, C> {
    /// The adapter on top of any transport, timer and clock.
    #[must_use]
    pub fn with_parts(transport: T, allowed: AllowedHosts, sleeper: S, clock: C) -> Self {
        Self {
            transport,
            allowed,
            sleeper,
            clock,
            cache: ResponseCache::default(),
        }
    }

    /// The body Modrinth answered `address` with, from memory when it is fresh.
    async fn fetch(&self, address: &Url) -> Result<Arc<[u8]>, ModSourceError> {
        if let Some(kept) = self.cache.get(address.as_str(), self.clock.elapsed()) {
            return Ok(kept);
        }
        let body: Arc<[u8]> = self.request(address).await?.into();
        self.cache
            .insert(address.as_str(), self.clock.elapsed(), &body);
        Ok(body)
    }

    async fn request(&self, address: &Url) -> Result<Vec<u8>, ModSourceError> {
        let address =
            ensure_allowed_url(&self.allowed, address.as_str()).map_err(|error| match error {
                UrlError::HostNotAllowed { host } => ModSourceError::HostNotAllowed { host },
                UrlError::Malformed | UrlError::NotHttps => ModSourceError::InvalidData,
            })?;
        let mut retries = 0;
        loop {
            let response = self
                .transport
                .get(&address)
                .await
                .map_err(transport_error)?;
            match response.status {
                STATUS_OK => return read_body(response.body).await,
                NOT_FOUND => return Err(ModSourceError::NotFound),
                TOO_MANY_REQUESTS => {
                    let wait = response.retry_after.unwrap_or(DEFAULT_WAIT);
                    if wait > MAX_WAIT || retries >= MAX_RETRIES {
                        return Err(ModSourceError::RateLimited {
                            retry_after: Some(wait),
                        });
                    }
                    retries += 1;
                    self.sleeper.sleep(wait).await;
                }
                500..=599 => return Err(ModSourceError::Unreachable),
                _ => return Err(ModSourceError::InvalidData),
            }
        }
    }

    async fn json<D: DeserializeOwned>(&self, address: Option<Url>) -> Result<D, ModSourceError> {
        let address = address.ok_or(ModSourceError::InvalidData)?;
        let body = self.fetch(&address).await?;
        serde_json::from_slice(&body).map_err(|_| ModSourceError::InvalidData)
    }

    /// Several projects or versions by identifier, in as many requests as the batch limit needs.
    async fn batch<D: DeserializeOwned>(
        &self,
        segment: &str,
        ids: &[&str],
    ) -> Result<Vec<D>, ModSourceError> {
        let mut found = Vec::new();
        for chunk in ids.chunks(MAX_BATCH) {
            let address = url(&[segment], &[("ids", json_list(chunk.iter().copied()))]);
            found.extend(self.json::<Vec<D>>(address).await?);
        }
        Ok(found)
    }
}

fn transport_error(error: TransportError) -> ModSourceError {
    match error {
        TransportError::Unreachable
        | TransportError::Interrupted
        | TransportError::RedirectRefused => ModSourceError::Unreachable,
    }
}

async fn read_body(mut body: impl ResponseBody) -> Result<Vec<u8>, ModSourceError> {
    let mut bytes = Vec::new();
    let mut chunk = Vec::new();
    while body.next_chunk(&mut chunk).await.map_err(transport_error)? {
        if bytes.len() + chunk.len() > ANSWER_LIMIT {
            return Err(ModSourceError::InvalidData);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

impl<T: HttpTransport, S: Sleeper, C: Clock> ModSource for ModrinthSource<T, S, C> {
    async fn search(&self, search: &ModSearch) -> Result<ModSearchPage, ModSourceError> {
        let page: SearchDto = self.json(search_url(search)).await?;
        let total = page.total();
        Ok(ModSearchPage {
            hits: page.into_projects(),
            total,
            offset: search.offset,
        })
    }

    async fn project(&self, id: &ProjectId) -> Result<ModProject, ModSourceError> {
        let dto: ProjectDto = self.json(url(&["project", id.as_str()], &[])).await?;
        dto.into_project().ok_or(ModSourceError::InvalidData)
    }

    async fn projects(&self, ids: &[ProjectId]) -> Result<Vec<ModProject>, ModSourceError> {
        let ids: Vec<&str> = ids.iter().map(ProjectId::as_str).collect();
        let found: Vec<ProjectDto> = self.batch("projects", &ids).await?;
        Ok(found
            .into_iter()
            .filter_map(ProjectDto::into_project)
            .collect())
    }

    async fn project_versions(
        &self,
        project: &ProjectId,
        target: &ModTarget,
    ) -> Result<Vec<ModVersion>, ModSourceError> {
        let address = project_versions_url(project.as_str(), target);
        let versions: Vec<VersionDto> = self.json(address).await?;
        Ok(versions
            .into_iter()
            .filter_map(VersionDto::into_version)
            // The server filters, but whatever it sent is checked against the target.
            .filter(|version| version.is_compatible(target))
            .collect())
    }

    async fn versions(&self, ids: &[ModVersionId]) -> Result<Vec<ModVersion>, ModSourceError> {
        let ids: Vec<&str> = ids.iter().map(ModVersionId::as_str).collect();
        let found: Vec<VersionDto> = self.batch("versions", &ids).await?;
        Ok(found
            .into_iter()
            .filter_map(VersionDto::into_version)
            .collect())
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
