# Universal Agent Theme

A dynamic background, live-wallpaper, and frosted-glass theme engine for **AI coding agents, Electron IDEs, terminals, shell prompts, and web AI UIs**. Built in native Rust (`agy-theme.exe` and `agy-theme-daemon.exe`) with ultra-low memory usage, on-demand **Lazy HTTP** media streaming, and zero modifications to core application binaries (`app.asar`).

![Universal Agent Theme Demo](docs/demo.webp)

---

## Architecture Overview

The system operates on a decoupled two-layer architecture to remain resilient across IDE, terminal, and agent updates:

1. **Multi-IDE Background Daemon & Rust HTTP Media Server (`src/daemon.rs`, `src/media.rs`, `agy-theme-daemon.exe`):**
   - Compiled with `windows_subsystem = "windows"` so it runs silently without a console window—no `Node.js`, `Python`, or `wscript.exe` required.
   - Automatically discovers `DevToolsActivePort` across **Antigravity, Cursor, VS Code, Windsurf, Kiro, Trae, and Claude Desktop**, attaching only to valid UI/workbench pages (`https://127.0.0.1:*`, `vscode-file://`, `app://`, `https://claude.ai`, `workbench`, `launchpad`) while ignoring local dev servers (`http://127.0.0.1:*`).
   - Enables `Page.setBypassCSP({ enabled: true })`, skips `Runtime.enable` to minimize V8 heap retention, and cleans up stale `Page.removeScriptToEvaluateOnNewDocument` entries before re-injecting.
   - Hosts a local HTTP Media Server via `std::net::TcpListener` on `127.0.0.1:47821` (or `AGY_MEDIA_PORT`) serving `/assets/*` and `/user_media/*` in 64 KiB streams, supporting `Range 206` for video, `Cache-Control: public, max-age=86400`, `/user_media_list`, `POST /upload` (64 KiB streaming MD5 deduplication), and `POST /delete_media`.
   - Watches `dist/theme_payload.js` by `(modified, len)` for hot-reloading, persists settings via `Runtime.addBinding` (`agySaveThemeConfig`) with atomic writes to `theme_config.json`, and syncs deltas (`skipSave: true`) across windows.

2. **Runtime Engine (`engine/*.js`), Lazy HTTP Bundler (`src/builder.rs`) & Universal Exporters (`src/exporters.rs`):**
   - `agy-theme.exe build` bundles `themes/themes.json` + `engine/*.js` into a lightweight `dist/theme_payload.js`—only small SVGs and 3 Mali WOFF2 font subsets are inlined; wallpapers, MP4 videos, starfield images, icons, and voices load on demand via the HTTP Media Server.
   - `agy-theme.exe apply [--preset <name>]` converts video presets into live looping animated GIFs (`ffmpeg`) for **Windows Terminal** & **WezTerm**, generates **Alacritty**, **Starship**, and **PowerShell (`PSReadLine`)** palettes for terminal CLI agents (`omp`, Claude Code, Codex, Gemini CLI), and exports a **Tampermonkey/Violentmonkey userscript** for **ChatGPT, Claude, and Gemini** web UIs.
   - `engine/core.js` maintains **0 global `:has()` selectors** and **0 global live `backdrop-filter: blur(...)`**, uses `ResizeObserver` instead of polling, revokes `blob:` URLs via LRU, pauses `<video>` when `document.hidden`, and pre-bakes frosted glass layers on an offscreen canvas (`syncPrebakedGlass`).

---

## Key Features

- **Universal Target Coverage:** Themes Electron IDEs & desktop agents via CDP, **live animated GIFs** in Windows Terminal & WezTerm behind CLI agents, shell prompts (Starship & PowerShell), Alacritty, and Web AI UIs.
- **Separate Static Image & Live Video Modes:** Independently manages uploaded images and videos; automatically saves history when selecting new files, with live previews and per-item deletion from disk.
- **Included Presets:** `Red Autumn Ronin` (`themes/assets/red-autumn-ronin.mp4`), `Ronin Crimson Dusk` (`themes/assets/red-autumn-ronin-poster.webp`), `Ember Slate` (pure-CSS dark obsidian), and `Shoji Daylight` (pure-CSS light glass).
- **Sketch Reveal Effect:** Extracts edges directly from the current video frame or wallpaper using multi-channel edge detection and curve smoothing.
- **Boot HUD & Custom Greetings:** Toggleable starfield startup sequence, custom greeting lines with offline-bundled Mali handwriting fonts, and random task-completion voice clips.

---

## System Requirements

- **For Electron IDEs / Desktop Agents:** Any supported app running with `--remote-debugging-port=0` (`DevToolsActivePort`; `install` patches shortcuts automatically).
- **For Terminals & Shell:** Windows Terminal, WezTerm, Alacritty, Starship, or PowerShell (optional `ffmpeg` on PATH to auto-convert `.mp4` presets into live `.gif` terminal backgrounds).
- **Runtime:** Only `target/release/` binaries (`agy-theme.exe` + `agy-theme-daemon.exe`) are needed—**no Node.js or Python required**. Rust (`cargo` / `rustc`) is only needed when compiling from source.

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
