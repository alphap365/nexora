//! UniFFI bindgen binary for nexora-core. Shipping the generator in
//! this crate (same `uniffi` version as the compiled `.so`) prevents
//! generator/runtime checksum mismatches. Usage:
//!
//! ```bash
//! cargo build --release            # host lib for metadata extraction
//! cargo run --bin uniffi-bindgen -- generate \
//!   --library target/release/libnexora_core.so \
//!   --language kotlin \
//!   --out-dir ../../apps/android/app/src/main/java
//! ```
fn main() {
    uniffi::uniffi_bindgen_main()
}
