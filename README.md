# Nexora

A small editorial news app: one Rust news engine, two clients.

- **nexora-core** (`core/`) — the shared engine. Built on
  [rsnews](https://github.com/alphap365/rsnews) (included as the `rsnews/`
  git submodule), it fetches and parses the curated RSS feeds, dedupes
  stories, caches them in memory with an offline seed fallback, and
  serves every client the same JSON shape.
- **backend** (`backend/`) — a Rust HTTP server exposing that engine as a
  JSON API and serving the bundled web reader.
- **android** (`android/`) — a Jetpack Compose app that embeds the same
  engine via JNI (`libnexora_core.so`). It needs no server and no
  endpoint: it fetches feeds on-device.

```text
                    ┌────────────────────────────┐
 RSS feeds ───────► │ nexora-core  (rsnews)      │
                    └────────────┬───────────────┘
                    ┌────────────┴───────────────┐
                    ▼                            ▼
        backend (HTTP + web reader)     android app (JNI, embedded)
```

## Project layout

```text
nexora/
├── core/                     shared Rust engine (+ JNI bridge, .so build script)
├── backend/                  HTTP API + web reader (wraps core)
├── android/                  Kotlin/Jetpack Compose app (embeds core via JNI)
├── rsnews/                   git submodule: the rsnews toolkit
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
  `android/` — nothing else to install.
- Clone with submodules: `git clone --recurse-submodules <this-repo-url>`
  (or run `git submodule update --init` in an existing clone). The
  backend and the native Android build both fail without `rsnews/`.

## Quick start — web reader

From `backend/`:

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
pwsh -File core/build-android.ps1   # Windows; equivalent cargo steps are in .github/workflows/ci.yml
cd android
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
   git -C rsnews fetch --tags
   git -C rsnews checkout <rsnews-tag>
   git add rsnews
   ```

   The Cargo path dependency (`rsnews = { path = "../rsnews" }` in
   `core/Cargo.toml`) does not change — only the gitlink moves.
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
- Headlines, summaries and images belong to their publishers; Nexora
  only aggregates and formats them.
