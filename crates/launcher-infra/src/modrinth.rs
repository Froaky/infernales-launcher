//! [`ModSource`](launcher_app::ports::ModSource) backed by Modrinth (API v2, `api.modrinth.com`).
//!
//! | Need | Request |
//! |---|---|
//! | Search | `GET /search?query=&facets=&index=&offset=&limit=` |
//! | One project | `GET /project/{id or slug}` |
//! | Several projects | `GET /projects?ids=["a","b"]` |
//! | Versions of a project for a Minecraft version and loader | `GET /project/{id}/version?game_versions=&loaders=&include_changelog=false` |
//! | Specific versions | `GET /versions?ids=["a","b"]` |
//!
//! Files are downloaded from `cdn.modrinth.com` by the verified downloader, never by this
//! adapter. Everything Modrinth sends is untrusted data: items that cannot be understood or
//! cannot be verified (a file without a SHA-512) are dropped, texts are cut to a sane length,
//! and no address is ever followed from here.
//!
//! **Modrinth's rules** (`docs.modrinth.com/api`): every request carries a `User-Agent` that
//! names the program and its public repository (see [`crate::http`]), there are at most 300
//! requests per minute per IP, and nothing is polled. A search is made when the player asks,
//! answers are kept for a minute in memory (so planning an install does not ask for what the
//! detail page just read), and on a `429` the adapter waits as long as the server asks, up to
//! a limit, then gives up with a clear error instead of hammering the service.

mod cache;
mod dto;
mod request;
mod source;

pub use source::ModrinthSource;
