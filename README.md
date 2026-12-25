# Nexora — a Kotlin + Rust (rsnews) news demo

Nexora is a small editorial news app for demo/review:

- **Rust** — the shared news engine in `core/` (nexora-core), built on [rsnews](https://github.com/alphap365/rsnews)
  (git submodule at `rsnews/`): fetch/parse the curated RSS feeds, dedupe,
  cache in memory. The `backend/` server wraps it in the JSON API below and
  serves the **web reader**; the Android app embeds the same crate via JNI.
- **Kotlin** — a Jetpack Compose app on Android talking to the embedded engine and mirroring the same paper-and-ink editorial design.

The Android app needs **no endpoint and no running server**: it calls the
embedded Rust engine directly (`libnexora_core.so`, JNI) and fetches feeds
on-device. The HTTP backend now serves only the web reader / development.

## Quick start (review the web reader now)

From the `backend/` folder:

```bash
cargo run --release
# now open http://127.0.0.1:8000
```

On Windows this machine has no Windows SDK on the default PATH, so build
from a Visual Studio developer shell (or run `vcvars64.bat` first):

```bat
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
cargo run --release
```

Set `HOST` / `PORT` env vars to change the bind address (default `127.0.0.1:8000`).

The server boots serving offline seed stories, fetches live feeds in the
background on startup, and refreshes every ~5 minutes. If no feeds are
reachable, it keeps the bundled offline sample so the demo never opens on a
blank screen.

rsnews is a **git submodule** at `rsnews/` (see `.gitmodules`), consumed
as a Cargo path dependency by `backend/`. Clone with
`git clone --recurse-submodules https://github.com/alphap365/nexora.git`
(or `git submodule update --init` in an existing clone); without the
submodule the backend will not build.

## Release / build strategy (GitHub Actions)

Two repos, two release cadences, one pin between them:

1. **rsnews** releases on its own tags (`vX.Y.Z`: version bump in
   `Cargo.toml` + `pyproject.toml`, then tag — its Build/Publish
   workflows produce the wheels/sdist and the PyPI release).
2. **Bump the pin:** in nexora, move the submodule gitlink to the rsnews
   release commit — `git -C rsnews fetch --tags && git -C rsnews checkout
   vX.Y.Z && git add rsnews` — and commit. The Cargo path dependency
   does not change; only the gitlink moves. (Right now the gitlink sits
   at `24d281f`, the post-v0.1.1 blank-image fix, ahead of the next
   rsnews tag.)
3. **nexora CI** (`.github/workflows/ci.yml`, on push to `main` + PRs)
   checks out submodules, runs `cargo test` + release build for the
   backend, then builds the native Android libraries from `core/`
   (NDK r28c + Rust Android targets; the `.so` files are gitignored) and
   the debug APK (JDK 17, SDK 35) with them packaged in `jniLibs/`.
4. **nexora Release** (`.github/workflows/release.yml`, on `v*` tags)
   builds the APK and the Linux backend binary and cuts a GitHub Release
   with both attached. Tagging nexora is the whole trigger — no manual
   artifact handling.

## Run the Kotlin app

Requirements on this machine: JDK 17, Android SDK (`C:\Android`, managed
with the `android` CLI) including NDK r28c, Rust with the Android targets,
Gradle (the wrapper in `android/` pins 8.9). No backend server is needed —
the engine is embedded in the APK.

```powershell
# 1. Build the Rust/native libraries into android/app/src/main/jniLibs/
#    (arm64-v8a + x86_64; the .so files are gitignored, CI builds them too)
android sdk install "ndk;28.2.13676358"   # once
pwsh -File core/build-android.ps1

# 2. Build + install the APK
cd android
.\gradlew.bat assembleDebug          # app\build\outputs\apk\debug\app-debug.apk
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

Boot an emulator (`android emulator start MediumTablet` or Android Studio)
or connect a device, then run `NexoraApp` — the first load fetches the feeds
on-device (a few seconds), later loads serve the in-process cache.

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

The engine pulls from the real RSS feeds of BBC News, BBC Technology, The Guardian, NPR, Al Jazeera, Ars Technica, ScienceDaily, MarketWatch and Hacker News via rsnews (`feeds::from_rss` + `process::dedupe_articles`). The web and Kotlin clients treat whichever feeds are up right now as the live edition.

## Known limits (review notes)

- Live articles carry publisher images when the feed provides them
  (rsnews ≥ the post-v0.1.1 image fix); feeds without media render the
  UI's gradient placeholder, and the summary is the body fallback.
- Headlines, summaries and images come from each publisher; Nexora only aggregates and formats them.
