//! Nexora desktop (Windows first, Linux later): the same feature set as
//! the Android app — live feed, topics, search, full-text articles,
//! bookmarks, recent searches — backed by the embedded nexora-core
//! engine (rsnews via JNI on Android, direct crate here; no HTTP
//! needed for reading). Accounts/sync talk to the backend server when
//! signed in; new-story notifications come from a background refresh
//! poll of the same engine.
//!
//! Module layout:
//! - `app`     — state and logic (engine, sync, notifications)
//! - `ui`      — egui rendering (feed / article / account window)
//! - `net`     — blocking HTTP for auth + sync (background threads)
//! - `persist` — local JSON files (bookmarks, recents, session)

mod app;
mod net;
mod persist;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1100.0, 750.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Nexora",
        options,
        Box::new(|cc| {
            ui::apply_visuals(&cc.egui_ctx);
            Ok(Box::new(app::App::new()))
        }),
    )
}
