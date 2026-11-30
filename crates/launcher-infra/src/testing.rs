//! Test doubles for the adapters of this crate.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use reqwest::Url;

use crate::transport::{HttpResponse, HttpTransport, ResponseBody, STATUS_OK, TransportError};

/// Size of the chunks of a literal body: small, so even short bodies arrive in pieces.
const LITERAL_CHUNK: usize = 7;
/// Size of the chunks of a generated body, like a real network read.
const GENERATED_CHUNK: usize = 64 * 1024;
const NOT_FOUND: u16 = 404;

/// What the fake server answers to one request.
#[derive(Debug, Clone)]
pub enum FakeReply {
    /// A response with a status and a body that may break before its end.
    Respond {
        status: u16,
        retry_after: Option<Duration>,
        body: FakeContent,
        is_cut: bool,
    },
    /// No response at all.
    Fail(TransportError),
}

/// The body of a fake response.
#[derive(Debug, Clone)]
pub enum FakeContent {
    /// These exact bytes.
    Literal(Vec<u8>),
    /// `len` bytes of [`pattern_byte`], produced on the fly so large bodies cost no memory.
    Generated { len: u64 },
}

/// The byte at `position` of a generated body.
#[allow(clippy::cast_possible_truncation)]
pub fn pattern_byte(position: u64) -> u8 {
    (position % 251) as u8
}

impl FakeReply {
    /// `200 OK` with `body`.
    pub fn ok(body: &[u8]) -> Self {
        Self::with_status(STATUS_OK, body)
    }

    /// A response with `status` and `body`.
    pub fn with_status(status: u16, body: &[u8]) -> Self {
        Self::Respond {
            status,
            retry_after: None,
            body: FakeContent::Literal(body.to_vec()),
            is_cut: false,
        }
    }

    /// `429 Too Many Requests` asking to wait `seconds`.
    pub fn rate_limited(seconds: u64) -> Self {
        Self::Respond {
            status: 429,
            retry_after: Some(Duration::from_secs(seconds)),
            body: FakeContent::Literal(Vec::new()),
            is_cut: false,
        }
    }

    /// `200 OK` with a generated body of `len` bytes.
    pub fn generated(len: u64) -> Self {
        Self::Respond {
            status: STATUS_OK,
            retry_after: None,
            body: FakeContent::Generated { len },
            is_cut: false,
        }
    }

    /// `200 OK` whose connection breaks after sending `body`.
    pub fn cut_after(body: &[u8]) -> Self {
        Self::Respond {
            status: STATUS_OK,
            retry_after: None,
            body: FakeContent::Literal(body.to_vec()),
            is_cut: true,
        }
    }
}

/// An [`HttpTransport`] that answers from a script, keyed by URL.
///
/// Each URL has a queue of replies; the last one repeats forever. Unknown URLs get `404`.
/// Every request is recorded, so tests can check that a refused URL was never requested.
#[derive(Debug, Default)]
pub struct FakeTransport {
    routes: Mutex<HashMap<String, VecDeque<FakeReply>>>,
    requests: Mutex<Vec<String>>,
}

impl FakeTransport {
    /// A transport that knows no URL.
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers `url` with `200 OK` and `body`.
    pub fn serve(self, url: &str, body: &[u8]) -> Self {
        self.reply(url, FakeReply::ok(body))
    }

    /// Queues `reply` for `url`.
    pub fn reply(self, url: &str, reply: FakeReply) -> Self {
        self.routes
            .lock()
            .unwrap()
            .entry(url.to_owned())
            .or_default()
            .push_back(reply);
        self
    }

    /// The URLs requested so far, in order.
    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    fn next_reply(&self, url: &str) -> FakeReply {
        let mut routes = self.routes.lock().unwrap();
        let Some(queue) = routes.get_mut(url) else {
            return FakeReply::with_status(NOT_FOUND, b"");
        };
        if queue.len() > 1 {
            queue.pop_front().unwrap()
        } else {
            queue.front().unwrap().clone()
        }
    }
}

impl HttpTransport for FakeTransport {
    type Body = FakeBody;

    fn get(
        &self,
        url: &Url,
    ) -> impl Future<Output = Result<HttpResponse<FakeBody>, TransportError>> + Send {
        self.requests.lock().unwrap().push(url.to_string());
        std::future::ready(self.answer(url))
    }
}

impl FakeTransport {
    fn answer(&self, url: &Url) -> Result<HttpResponse<FakeBody>, TransportError> {
        match self.next_reply(url.as_str()) {
            FakeReply::Fail(error) => Err(error),
            FakeReply::Respond {
                status,
                retry_after,
                body,
                is_cut,
            } => Ok(HttpResponse {
                status,
                retry_after,
                body: FakeBody {
                    content: body,
                    position: 0,
                    is_cut,
                },
            }),
        }
    }
}

/// The body of a [`FakeTransport`] response.
#[derive(Debug)]
pub struct FakeBody {
    content: FakeContent,
    position: u64,
    is_cut: bool,
}

impl FakeBody {
    fn fill(&mut self, chunk: &mut Vec<u8>) {
        match &self.content {
            FakeContent::Literal(bytes) => {
                let start = usize::try_from(self.position).unwrap();
                let end = bytes.len().min(start + LITERAL_CHUNK);
                chunk.extend_from_slice(&bytes[start..end]);
            }
            FakeContent::Generated { len } => {
                let end = (*len).min(self.position + GENERATED_CHUNK as u64);
                chunk.extend((self.position..end).map(pattern_byte));
            }
        }
        self.position += chunk.len() as u64;
    }
}

impl ResponseBody for FakeBody {
    fn next_chunk(
        &mut self,
        chunk: &mut Vec<u8>,
    ) -> impl Future<Output = Result<bool, TransportError>> + Send {
        chunk.clear();
        self.fill(chunk);
        std::future::ready(match (chunk.is_empty(), self.is_cut) {
            (false, _) => Ok(true),
            (true, false) => Ok(false),
            (true, true) => Err(TransportError::Interrupted),
        })
    }
}

/// A folder under the system temporary directory, removed when dropped.
#[derive(Debug)]
pub struct TempDir(PathBuf);

impl TempDir {
    /// Creates a new empty folder, unique within this test run.
    pub fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("infernales-test-{}-{unique}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The folder.
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Every file under the folder, as paths relative to it with `/` separators, sorted.
    pub fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        collect_files(&self.0, &self.0, &mut files);
        files.sort();
        files
    }
}

fn collect_files(root: &Path, folder: &Path, files: &mut Vec<String>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_files(root, &path, files);
        } else {
            let relative = path.strip_prefix(root).unwrap();
            files.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
