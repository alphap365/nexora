//! nexora-core — the Nexora news engine, shared by every client:
//!
//! - the Rust backend server (`backend/`) wraps [`Store`] in HTTP, and
//! - the Android app embeds this crate as `libnexora_core.so` and calls
//!   it through JNI ([`jni`], behind the `jni` feature) — no server or
//!   endpoint needed on-device.
//!
//! Fetching/parsing/dedupe are delegated to the rsnews engine
//! (`feeds::from_rss` + `process::dedupe_articles`); this crate owns the
//! Nexora taxonomy mapping, the API model conversion, seed fallback and
//! the in-memory cache. JSON shapes are the contract both clients parse.

pub mod models;
pub mod seed;
pub mod sources;
pub mod store;

#[cfg(feature = "jni")]
pub mod jni;

pub use store::{article_json, feed_json, Store};
