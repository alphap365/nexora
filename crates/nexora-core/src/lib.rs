//! nexora-core — the Nexora news engine, shared by every client:
//!
//! - the Rust backend server (`apps/backend/`) wraps [`Store`] in HTTP,
//! - the desktop app (`apps/desktop/`) embeds this crate directly, and
//! - the Android app embeds this crate as `libnexora_core.so` and calls
//!   it through generated UniFFI Kotlin bindings (`dev.nexora.core`) —
//!   no server or endpoint needed on-device.
//!
//! Fetching/parsing/dedupe are delegated to the rsnews engine
//! (`feeds::from_rss` + `process::dedupe_articles`); this crate owns the
//! Nexora taxonomy mapping, the API model conversion, seed fallback and
//! the in-memory cache. The HTTP JSON shapes and the UniFFI records in
//! [`uniffi_api`] expose the same data to every client.

pub mod models;
pub mod seed;
pub mod sources;
pub mod store;
pub mod uniffi_api;

// Registers the UniFFI FFI symbols in the cdylib (libnexora_core.so).
uniffi::setup_scaffolding!();

pub use store::{article_json, feed_json, Store};
