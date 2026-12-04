# Antigravity Custom Theme Mod — Tawa Rust Edition

A dynamic background, boot screen, and frosted glass theme customizer for **Antigravity** that works without modifying core application files (`app.asar`). **Tawa Rust Edition** completely replaces the legacy Node.js daemon, Python bundler, and VBS scripts with two native executables (`agy-theme.exe` and `agy-theme-daemon.exe`) featuring ultra-low memory usage and on-demand resource loading (**Lazy HTTP**).

![Antigravity Custom Theme Demo](docs/demo.webp)

> Developed and extended from the open-source [antigravity-custom-theme-skill](https://github.com/giakiet22102006/antigravity-custom-theme-skill) project (MIT License).

---

## Architecture Overview

The system operates on a decoupled two-layer architecture to remain resilient across Antigravity updates:

1. **Background Daemon & Rust HTTP Media Server (`src/daemon.rs`, `src/media.rs`, `agy-theme-daemon.exe`):**
   - Compiled with `windows_subsystem = "windows"` so it runs silently without a console window—no `Node.js`, `Python`, or `wscript.exe` required.
   - Automatically detects Antigravity's `DevToolsActivePort`, attaching only to valid UI pages (`https://127.0.0.1:*`, `workbench`, `launchpad`) while completely ignoring local dev servers (`http://127.0.0.1:*`).
   - Enables `Page.setBypassCSP({ enabled: true })`, skips `Runtime.enable` to minimize V8 heap retention, and cleans up stale `Page.removeScriptToEvaluateOnNewDocument` entries before re-injecting.
   - Hosts a local HTTP Media Server via `std::net::TcpListener` on `127.0.0.1:47821` (or `AGY_MEDIA_PORT`) serving `/assets/*` and `/user_media/*` in 64 KiB streams, supporting `Range 206` for video, `Cache-Control: public, max-age=86400`, `/user_media_list`, `POST /upload` (64 KiB streaming MD5 deduplication), and `POST /delete_media`.
   - Watches `dist/theme_payload.js` by `(modified, len)` for timely hot-reloading, persists settings via `Runtime.addBinding` (`agySaveThemeConfig`) with atomic writes to `theme_config.json`, and syncs deltas (`skipSave: true`) across windows.

2. **Runtime Theme Engine (`engine/core.js`, `engine/boot.js`, `engine/studio.js`, `engine/reveal.js`) & Lazy HTTP Bundler (`src/builder.rs`):**
   - `agy-theme.exe build` bundles `themes/themes.json` + `engine/*.js` into a lightweight `dist/theme_payload.js`: only small SVGs and 3 Mali WOFF2 font subsets are inlined; all wallpapers, MP4 videos, starfield images, icons, and voices stay as relative paths loaded on demand via the HTTP Media Server.
   - `engine/core.js` maintains **0 global `:has()` selectors** and **0 global live `backdrop-filter: blur(...)`**, uses `ResizeObserver` instead of polling in `tick()`, uses `blob:` URLs with LRU revocation, pauses `<video>` when `document.hidden`, and pre-bakes frosted glass layers on an offscreen canvas (`syncPrebakedGlass`).

---

## Key Features

- **Separate Static Image & Live Video Modes:** Independently manages uploaded images and videos; automatically saves history when selecting new files, with live previews and per-item deletion from disk.
- **Included Presets:** `Red Autumn Ronin` (`themes/assets/red-autumn-ronin.mp4`), `Ronin Crimson Dusk` (`themes/assets/red-autumn-ronin-poster.webp`), `Ember Slate` (pure-CSS dark obsidian), and `Shoji Daylight` (pure-CSS light glass).
- **Sketch Reveal Effect:** Extracts edges directly from the current video frame or wallpaper using multi-channel edge detection and curve smoothing.
- **Boot HUD:** Starfield startup sequence with 4 Arisu-Tawa voice clips, toggleable or replayable from the settings modal.
- **Custom Greetings:** Edit a list of random greeting lines shown on empty chat screens using offline-bundled Mali handwriting fonts.
- **Task Completion Voice:** Supports uploading multiple audio files (`.mp3`, `.wav`, `.ogg`, `.m4a`, `.aac`, `.flac`), playing a random clip when a task completes and releasing the audio object immediately afterward.
- **Chat Frame & Avatar Customization:** Customize the composer frame, message bubbles, User/Agent avatars (auto-compressed to WebP), background dimming, and glass blur.

---

## System Requirements

- **Antigravity** running with a CDP debugging port (`DevToolsActivePort`; the `install` command automatically adds `--remote-debugging-port=0` to shortcuts if missing).
- **To run on Windows / macOS / Linux:** Only the binaries in `target/release/` (`agy-theme.exe` + `agy-theme-daemon.exe`) are needed—**no Node.js or Python required at runtime**.
- **Rust toolchain (`cargo` / `rustc`)** is only needed when compiling from source.

---

## Installation & Usage

### Quickest Method on Windows: Interactive Launcher

Run **`agy-theme.bat`** in the repository root (or from PowerShell):

```powershell
.\agy-theme.bat install
```

If binaries are not yet in `target/release/`, `agy-theme.bat` will automatically run `cargo build --release` on first launch and then execute the command or open the menu.

### Manual Script / CLI Setup

1. **Compile Release Binaries (when building from source):**

```powershell
cargo build --release
```

2. **Bundle `dist/theme_payload.js` (Lazy HTTP):**

```powershell
.\target\release\agy-theme.exe build
```

3. **Install Auto-Start & Launch Background Daemon:**

- **On Windows (PowerShell):**

```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\install-win.ps1"
```

This runs `agy-theme.exe install`: adds `--remote-debugging-port=0` to Antigravity shortcuts if missing, registers the `AntigravityCustomTheme` Windows Scheduled Task (running `agy-theme-daemon.exe` at logon, with a Startup `.lnk` fallback if permissions are restricted), and cleans up any legacy `silent-start.vbs`.

- **On macOS / Linux (Bash):**

```bash
bash scripts/install-unix.sh
```

Supports `install` (LaunchAgent on macOS / `systemd --user` on Linux), `--foreground`, `stop`, `status`, and `uninstall`.

4. **Check Daemon Status, RAM & Live CDP:**

```powershell
.\target\release\agy-theme.exe status
.\target\release\agy-theme.exe verify
.\target\release\agy-theme.exe themes
```

A passing `verify` reports `PASS` with `themeActive: true`, `hasSelectorCount: 0`, `hasLiveBlurRule: false`, `settingsTriggerPresent: true`, and `composerPresent: true`. To open the customizer in Antigravity, click **Custom theme** in the left sidebar.

---

## Universal Targets (IDEs, Terminals, Shell & Web AI)

The same preset can be exported beyond Antigravity. `src/paths.rs` discovers every active `DevToolsActivePort` under the supported Electron IDEs and agents (**Antigravity, Cursor, VS Code, Windsurf, Kiro, Trae, Claude Desktop**), and `src/exporters.rs` turns the selected preset into native config snippets.

```powershell
# Export all six targets to dist/exports/ (defaults to the first preset)
.\target\release\agy-theme.exe export [--preset "Gemini-chan Live"]

# Export and also patch the local Windows Terminal settings.json (creates a .bak backup)
.\target\release\agy-theme.exe apply [--preset "Gemini-chan Live"]
```

Generated outputs in `dist/exports/`:

| File | Target |
| :--- | :--- |
| `windows-terminal-scheme.json` | Windows Terminal color scheme (`apply` also patches `profiles.defaults`) |
| `wezterm_theme.lua` | WezTerm `apply_to_config(config)` module |
| `alacritty_theme.toml` | Alacritty colors and window opacity |
| `starship.toml` | Starship prompt palette |
| `powershell_theme.ps1` | PSReadLine / ANSI palette script (dot-source in `$PROFILE`) |
| `web-ai-theme.user.js` | Browser userscript for ChatGPT, Claude, and Gemini web UIs |

---

## Uninstall

To stop the background daemon, remove the Scheduled Task / LaunchAgent / systemd service, and restore the default UI on open Antigravity windows:

```powershell
.\target\release\agy-theme.exe uninstall
```

---

## Performance Benchmarks (Legacy Node/Python vs Tawa Rust Edition)

Measured directly on the same Windows machine and live Antigravity window (CDP port `53262`):

| Metric | Before (Node/Python) | After (Tawa Rust Edition) | Improvement |
| :--- | :--- | :--- | :--- |
| **Daemon Working Set RAM** | `63.06 MB` (P0: `60.71 MB`) | **`1.62 – 1.64 MB`** | **~38.5×** lower |
| **Daemon Private Memory** | `86.42 MB` (P0: `80.68 MB`) | **`0.95 – 1.34 MB`** | **~64.5× – 90.9×** lower |
| **`dist/theme_payload.js`** | `1,786,039 bytes` (`1,744.2 KB`) | **`285,252 bytes` (`278.6 KB`)** | **6.26×** smaller |
| **Payload build time** | Python script + Pillow | **`1 ms`** (`agy-theme.exe build`) | Instant |
| **Active `<style>` (`styleBytes`)** | `53,020 bytes` | **`22,610 bytes`** | **57.4%** smaller |
| **Global CSS `:has()`** | `7` rules | **`0`** (`hasSelectorCount: 0`) | **100%** eliminated |
| **Live `backdrop-filter: blur()`** | `1` (`blur(10px)` on modal) | **`0`** (`hasLiveBlurRule: false`) | **100%** eliminated |
| **Sidebar `Custom theme` button** | `settingsTriggerPresent: false` | **`settingsTriggerPresent: true`** | 100% fixed |
| **`themes/user_media/` storage** | `16` files (6 duplicate MP4s) | **`10` files** (`48.58 MB` reclaimed) | `0` duplicates |

---

## Directory Structure

```text
.
├── src/
│   ├── lib.rs                 # agy_theme library and UTC timestamp helper
│   ├── main.rs                # agy-theme CLI (build, daemon, start, stop, status, install, uninstall, verify, themes, export, apply)
│   ├── bin/daemon.rs          # Windowless background binary agy-theme-daemon
│   ├── builder.rs             # Lazy HTTP payload bundler (themes.json + engine/*.js -> dist/theme_payload.js)
│   ├── exporters.rs           # Universal export (Windows Terminal, WezTerm, Alacritty, Starship, PowerShell, userscript)
│   ├── media.rs               # Pure std::net HTTP Media Server (Range 206, 64 KiB MD5 upload, delete_media)
│   ├── daemon.rs              # CDP session loop, file watcher by (mtime, size), delta sync
│   ├── cdp.rs                 # HTTP /json, Antigravity target filter, evaluate_once, verify_live
│   ├── ws.rs                  # Pure-Rust RFC 6455 WebSocket client (SHA-1 + 8 KiB masked frames)
│   ├── config.rs              # Atomic theme_config.json reader/merger and daemon.log rotation
│   ├── installer.rs           # Task Scheduler, shortcut CDP flag, LaunchAgent / systemd setup/teardown
│   ├── md5.rs                 # Pure-Rust RFC 1321 streaming 64 KiB MD5
│   ├── paths.rs               # Auto-detect root, DevToolsActivePort, and sibling binaries
│   └── sys.rs                 # Win32 / Unix PID, memory stats, working-set trim, detached spawn
├── tests/
│   └── integration_tests.rs   # 7 integration tests: CLI, Lazy HTTP builder, HTTP Range/upload/delete, CDP, config/MD5, export
├── engine/
│   ├── boot.js                # Starfield Boot HUD & Tawa Voice sequence
│   ├── core.js                # Runtime theme engine (0 :has(), 0 live blur, pre-baked glass)
│   ├── reveal.js              # Sketch Reveal edge extraction & wash effect
│   └── studio.js              # Theme Studio modal UI & media library manager
├── scripts/
│   ├── install-win.ps1        # PowerShell wrapper calling target/release/agy-theme.exe install
│   └── install-unix.sh        # Bash wrapper for macOS / Linux
├── themes/
│   ├── themes.json            # Theme preset definitions
│   ├── assets/                # Default videos, posters, Mali WOFF2 fonts, and audio
│   └── user_media/            # User-uploaded media
├── docs/
│   └── demo.webp              # Animated UI demo for README
├── references/
│   └── theme-schema.md        # themes.json schema documentation
├── agy-theme.bat              # Interactive Windows CLI launcher
├── Cargo.toml                 # agy-theme crate manifest & release LTO/opt-level="s" config
├── SKILL.md                   # Skill specification
└── LICENSE                    # MIT License
```

---

## License

Released under the **MIT** License — see [LICENSE](LICENSE) for details.
