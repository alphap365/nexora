# Nexora

A small editorial news app: one Rust news engine, two clients.

- **nexora-core** (`crates/nexora-core/`) - the shared engine. Built on
  [rsnews](https://github.com/alphap365/rsnews) (included as the
  `third_party/rsnews/` git submodule), it fetches and parses the curated RSS feeds, dedupes
  stories, caches them in memory with an offline seed fallback, and
  serves every client the same JSON shape.
- **backend** (`apps/backend/`) - a Rust HTTP server exposing that engine as a
  JSON API and serving the bundled web reader.
- **android** (`apps/android/`) - a Jetpack Compose app that embeds the same
  engine via UniFFI (`libnexora_core.so`). It needs no server and no
  endpoint: it fetches feeds on-device.
- **desktop** (`apps/desktop/`) - a Rust/egui app (Windows first; Linux from
  the same crate next) embedding the same engine directly, with the
  same feature set as Android.

```text
                    ┌────────────────────────────┐
 RSS feeds ───────► │ nexora-core  (rsnews)      │
                    └────────────┬───────────────┘
                    ┌────────────┴───────────────┐
                    ▼                            ▼
        backend (HTTP + web reader)     android app (UniFFI, embedded)
```

## Features

**Engine (nexora-core, on rsnews)**

- Embedded in the Android app via UniFFI — no server or endpoint needed;
  the same engine backs the HTTP backend and web reader.
- Live aggregation from 10 curated RSS feeds with rsnews dedupe,
  in-memory cache with 5-minute refresh, and an offline seed fallback.
- Publisher images taken from feed media/enclosures when present.
- Full-text extraction when a story is opened (rsnews
  `get_article`: JSON-LD → Open Graph → DOM heuristics), cached
  in-process; stories that cannot be extracted fall back to the summary.

**Android app**

- Editorial feed with lead story, topic row
  (Top / World / Technology / Science / Business / Culture), relative
  timestamps and read times.
- Search with debounce and persisted recent searches (clearable).
- Bookmarks on feed cards and the article screen, persisted locally and
  collected under a **Saved** topic that also works offline.
- Pull-to-refresh, share sheet, and skeleton / offline / error states.

**Desktop app (`apps/desktop/`)**

- Windows-first egui client on the embedded engine: topics, search with
  recent searches, lead-story feed, full-text article view, bookmarks —
  with the same local persistence as Android. Linux follows from the
  same crate.

**Accounts, sync & notifications**

- Optional accounts on the backend (register/sign-in, Argon2-hashed
  passwords, bearer-token sessions).
- Cross-device sync of bookmarks and recent searches: merge on
  sign-in, push on change — Android and desktop. Guest mode stays
  fully local; the reading engine itself never needs the server.
- New-story notifications from a background refresh poll: in-app +
  OS toast on desktop, WorkManager periodic check (15 min) with a
  system notification on Android.

**Web reader (`apps/backend/`)**

- The same feed, search and article views in the browser over the JSON
  API, including extracted full text when available.

## Design language

Android and desktop share one visual system so the apps feel like the
same product on every platform:

- **Tokens:** paper background `#F7F4EE`, ink `#14110E`, accent red
  `#C7422B`, hairline `#D9D2C6`, muted `#6B6257`, white cards.
- **Type:** serif display headlines with sans body/labels (desktop uses
  strong sans headings — egui's bundled fonts).
- **Components:** rounded cards (hero + story cards), category pills,
  hue-gradient placeholders behind publisher images (real images load
  over them), relative timestamps ("5 min ago") and read times everywhere.
- **Layout:** Android — top bar, topic chips, card feed, article with a
  bottom action bar (Save / Share / Original). Desktop — the same cards
  in a sidebar + two-column grid shell.

## Project layout

```text
nexora/
├── Cargo.toml                Rust workspace (core + backend + desktop)
├── apps/
│   ├── android/              Kotlin/Jetpack Compose app (embeds core via UniFFI)
│   ├── desktop/              Rust/egui desktop app (embeds core directly)
│   └── backend/              HTTP API + web reader + accounts/sync (wraps core)
├── crates/
│   └── nexora-core/          shared Rust engine (+ UniFFI surface, .so build script)
├── third_party/rsnews/       git submodule: the rsnews toolkit
├── docs/                     product roadmap
├── .github/workflows/        CI + Release (see "Release / build strategy")
└── README.md
```

## Prerequisites

- **Rust** stable (`rustup`). On Windows, build from a Visual Studio
  Developer Command Prompt (or run the `vcvars64.bat` from your Visual
  Studio installation first) so the MSVC linker is on `PATH`.
- **JDK 17** and the **Android SDK** (platform 35, build-tools 35) with
  **NDK r28c** — install with your SDK manager of choice, e.g.
  `android sdk install "platforms;android-35" "build-tools;35.0.0" "ndk;28.2.13676358"`
  (Android CLI / `sdkmanager`). Gradle itself comes from the wrapper in
  `apps/android/` - nothing else to install.
- Clone with submodules: `git clone --recurse-submodules <this-repo-url>`
  (or run `git submodule update --init` in an existing clone). The
  backend and the native Android build both fail without `third_party/rsnews/`.

## Quick start — web reader

From `apps/backend/`:

```bash
cargo run --release
# open http://127.0.0.1:8000
```

The server starts on the offline seed stories, fetches the live feeds in
the background, and refreshes every ~5 minutes. `HOST` / `PORT` env vars
override the bind address (default `127.0.0.1:8000`).

## Android app

The app embeds the engine — there is no server to start and no URL to
configure. The native libraries are build artifacts (gitignored), so
build them once before Gradle:

```powershell
pwsh -File crates/nexora-core/build-android.ps1   # Windows; equivalent cargo steps are in .github/workflows/ci.yml
cd apps/android
./gradlew assembleDebug             # (gradlew.bat on Windows)
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Boot any emulator or connect a device, then launch the app. The first
load fetches the feeds on-device (a few seconds); later loads serve the
in-process cache. Offline, it falls back to the bundled seed stories.

## Release / build strategy

Two repositories, two release cadences, one pin between them:

1. **rsnews** releases on its own version tags (its Build/Publish
   workflows produce the platform wheels, sdist, and PyPI release).
2. **Bump the pin** in nexora by moving the submodule gitlink to the
   rsnews release commit and committing the result:

   ```bash
   git -C third_party/rsnews fetch --tags
   git -C third_party/rsnews checkout <rsnews-tag>
   git add third_party/rsnews
   ```

   The Cargo path dependency (`rsnews = { path = "../third_party/rsnews" }` in
   `crates/nexora-core/Cargo.toml`) does not change - only the gitlink moves.
3. **CI** (`.github/workflows/ci.yml`, on pushes to `main` and pull
   requests) checks out submodules, tests and builds the backend, builds
   the native Android libraries and the debug APK.
4. **Release** (`.github/workflows/release.yml`, on version tags) builds
   the APK and the backend binary and attaches both to a GitHub Release.

## API

| Method | Path | Notes |
| --- | --- | --- |
| `GET` | `/api/health` | Engine + cache status |
| `GET` | `/api/categories` | Topics and current counts |
| `GET` | `/api/articles?category=&q=&limit=&offset=` | Feed of stories |
| `GET` | `/api/articles/{id}` | Single story |
| `POST` | `/api/refresh` | Trigger a fresh fetch (returns `202`) |

Topics: `top`, `world`, `tech`, `science`, `business`, `culture`.

## Sources

BBC News, BBC Technology, The Guardian, NPR, Al Jazeera, Ars Technica,
ScienceDaily, MarketWatch and Hacker News — via rsnews
(`feeds::from_rss` + `process::dedupe_articles`). Whichever feeds are
reachable right now form the live edition.

## Known limits

- Articles carry publisher images when the feed provides media; feeds
  without media render the UI's gradient placeholder, and the summary is
  the body fallback.
- Full-text extraction depends on what each publisher page exposes;
  some stories remain summary-only.
- Linux desktop builds follow from the same crate (Windows first).
- Notifications are periodic polls (desktop 5 min, Android 15 min via
  WorkManager), not realtime push.
- Headlines, summaries and images belong to their publishers; Nexora
  only aggregates and formats them.
