use crate::paths::AppPaths;
use crate::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ExportReport {
    pub preset_name: String,
    pub exports_dir: PathBuf,
    pub generated_files: Vec<PathBuf>,
    pub applied_targets: Vec<String>,
}

struct PresetTokens {
    name: String,
    primary: String,
    secondary: String,
    text_color: String,
    bg_hex: String,
    surface_hex: String,
    wallpaper_rel: String,
    video_rel: String,
    is_light: bool,
}

fn parse_rgb_triplet_to_hex(triplet: &str, fallback: &str) -> String {
    let parts: Vec<u8> = triplet
        .split(',')
        .filter_map(|s| s.trim().parse::<u8>().ok())
        .collect();
    if parts.len() >= 3 {
        format!("#{:02x}{:02x}{:02x}", parts[0], parts[1], parts[2])
    } else {
        fallback.to_string()
    }
}

fn load_preset(themes_json: &Path, requested: Option<&str>) -> Result<PresetTokens> {
    let raw = fs::read_to_string(themes_json)?;
    let root: Value = serde_json::from_str(&raw)?;
    let obj = root
        .as_object()
        .ok_or("themes.json must be a JSON object")?;
    if obj.is_empty() {
        return Err("themes.json contains no presets".into());
    }

    let (name, entry) = if let Some(req) = requested {
        obj.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(req))
            .map(|(k, v)| (k.clone(), v))
            .ok_or_else(|| format!("Preset '{req}' not found in themes.json"))?
    } else {
        let (k, v) = obj.iter().next().unwrap();
        (k.clone(), v)
    };

    let str_field = |key: &str, default: &str| -> String {
        entry
            .get(key)
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(default)
            .to_string()
    };

    let is_light = entry
        .get("isLight")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let overlay_rgb = str_field("overlayRgb", if is_light { "241, 245, 249" } else { "12, 10, 18" });
    let bg_hex = parse_rgb_triplet_to_hex(&overlay_rgb, if is_light { "#f1f5f9" } else { "#0c0a12" });
    let surface_hex = if is_light { "#e2e8f0" } else { "#18141c" }.to_string();

    Ok(PresetTokens {
        name,
        primary: str_field("primary", "#ef4444"),
        secondary: str_field("secondary", "#f59e0b"),
        text_color: str_field("textColor", if is_light { "#0f172a" } else { "#f8fafc" }),
        bg_hex,
        surface_hex,
        wallpaper_rel: str_field("wallpaper", ""),
        video_rel: str_field("wallpaperVideo", ""),
        is_light,
    })
}

fn resolve_abs_asset(paths: &AppPaths, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.starts_with("data:") {
        return None;
    }
    let clean = rel.trim_start_matches('/');
    let p = paths.themes_dir.join(clean);
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn build_windows_terminal_scheme(t: &PresetTokens) -> Value {
    let scheme_name = format!("AgentTheme - {}", t.name);
    if t.is_light {
        json!({
            "name": scheme_name,
            "background": t.bg_hex,
            "foreground": t.text_color,
            "cursorColor": t.primary,
            "selectionBackground": t.secondary,
            "black": "#1e293b",
            "red": t.primary,
            "green": "#16a34a",
            "yellow": t.secondary,
            "blue": "#2563eb",
            "purple": "#9333ea",
            "cyan": "#0891b2",
            "white": "#f8fafc",
            "brightBlack": "#475569",
            "brightRed": t.primary,
            "brightGreen": "#22c55e",
            "brightYellow": t.secondary,
            "brightBlue": "#3b82f6",
            "brightPurple": "#a855f7",
            "brightCyan": "#06b6d4",
            "brightWhite": "#ffffff"
        })
    } else {
        json!({
            "name": scheme_name,
            "background": t.bg_hex,
            "foreground": t.text_color,
            "cursorColor": t.primary,
            "selectionBackground": t.primary,
            "black": "#0f111a",
            "red": t.primary,
            "green": "#4ade80",
            "yellow": t.secondary,
            "blue": "#60a5fa",
            "purple": "#c084fc",
            "cyan": "#22d3ee",
            "white": "#e2e8f0",
            "brightBlack": "#475569",
            "brightRed": t.primary,
            "brightGreen": "#86efac",
            "brightYellow": t.secondary,
            "brightBlue": "#93c5fd",
            "brightPurple": "#d8b4fe",
            "brightCyan": "#67e8f9",
            "brightWhite": "#f8fafc"
        })
    }
}

fn theme_slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut pending_dash = false;
    for ch in name.chars() {
        let c = ch.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            out.push(c);
        } else {
            pending_dash = true;
        }
    }
    if out.is_empty() {
        "agent-theme".to_string()
    } else {
        out
    }
}

/// Oh My Posh / omp (the coding-agent CLI) theme JSON. Custom themes live in
/// `<agentDir>/themes/<name>.json` and every color token below is required by its schema.
fn build_omp_theme(t: &PresetTokens) -> Value {
    let slug = theme_slug(&t.name);
    let (
        ink, muted, dim, line, surface, deep, success, error, warning, violet, sky,
    ) = if t.is_light {
        (
            "#0f172a", "#475569", "#64748b", "#cbd5e1", "#e2e8f0", "#f1f5f9", "#15803d",
            "#be123c", "#b45309", "#7c3aed", "#0369a1",
        )
    } else {
        (
            "#f8fafc", "#b9aec4", "#7a6b86", "#3f3350", "#190f22", "#120b16", "#7fe0b0",
            "#ff6b8a", "#ffd166", "#c4a7ff", "#8ec5ff",
        )
    };

    json!({
        "name": slug,
        "colors": {
            "accent": t.primary,
            "border": line,
            "borderAccent": t.primary,
            "borderMuted": surface,
            "success": success,
            "error": error,
            "warning": warning,
            "muted": muted,
            "dim": dim,
            "text": ink,
            "thinkingText": muted,

            "selectedBg": surface,
            "userMessageBg": deep,
            "customMessageBg": surface,
            "toolPendingBg": deep,
            "toolSuccessBg": if t.is_light { "#dcfce7" } else { "#14261f" },
            "toolErrorBg": if t.is_light { "#ffe4e6" } else { "#2a1420" },
            "statusLineBg": t.bg_hex,

            "userMessageText": ink,
            "customMessageText": ink,
            "customMessageLabel": t.secondary,
            "toolTitle": ink,
            "toolOutput": muted,
            "assistantMessageText": ink,

            "mdHeading": t.primary,
            "mdLink": sky,
            "mdLinkUrl": t.secondary,
            "mdCode": ink,
            "mdCodeBlock": ink,
            "mdCodeBlockBorder": line,
            "mdQuote": muted,
            "mdQuoteBorder": t.secondary,
            "mdHr": line,
            "mdListBullet": t.primary,

            "toolDiffAdded": success,
            "toolDiffRemoved": error,
            "toolDiffContext": muted,

            "syntaxComment": dim,
            "syntaxKeyword": t.primary,
            "syntaxFunction": sky,
            "syntaxVariable": ink,
            "syntaxString": success,
            "syntaxNumber": warning,
            "syntaxType": violet,
            "syntaxOperator": sky,
            "syntaxPunctuation": muted,

            "thinkingOff": line,
            "thinkingMinimal": dim,
            "thinkingLow": sky,
            "thinkingMedium": t.secondary,
            "thinkingHigh": violet,
            "thinkingXhigh": t.primary,
            "thinkingMax": error,

            "bashMode": sky,
            "pythonMode": violet,
            "btwMode": t.primary,

            "statusLineSep": line,
            "statusLineModel": violet,
            "statusLinePath": t.secondary,
            "statusLineGitClean": success,
            "statusLineGitDirty": warning,
            "statusLineContext": sky,
            "statusLineSpend": sky,
            "statusLineStaged": success,
            "statusLineDirty": warning,
            "statusLineUntracked": error,
            "statusLineOutput": ink,
            "statusLineCost": warning,
            "statusLineSubagents": t.primary
        },
        "terminal": {
            "background": t.bg_hex,
            "foreground": ink,
            "ansi": [
                t.bg_hex, t.primary, success, warning, t.secondary, violet, sky, ink,
                dim, t.primary, success, warning, sky, violet, sky, ink
            ]
        },
        "export": {
            "pageBg": t.bg_hex,
            "cardBg": surface,
            "infoBg": surface
        }
    })
}

fn omp_custom_themes_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("PI_CODING_AGENT_DIR") {
        return Some(PathBuf::from(dir).join("themes"));
    }
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|home| PathBuf::from(home).join(".omp").join("agent").join("themes"))
}

fn apply_omp(theme: &Value, slug: &str) -> Vec<String> {
    let mut applied = Vec::new();
    let Some(dir) = omp_custom_themes_dir() else {
        return applied;
    };
    if fs::create_dir_all(&dir).is_err() {
        return applied;
    }
    let path = dir.join(format!("{slug}.json"));
    let Ok(body) = serde_json::to_string_pretty(theme) else {
        return applied;
    };
    if fs::write(&path, body).is_err() {
        return applied;
    }
    applied.push(format!("omp theme file ({})", path.display()));

    let exe = if cfg!(windows) { "omp.exe" } else { "omp" };
    let installed = std::process::Command::new(exe)
        .args(["config", "set", "theme.dark", slug])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if installed {
        applied.push(format!("omp theme.dark = {slug}"));
    }
    applied
}

fn apply_windows_terminal(
    _t: &PresetTokens,
    scheme: &Value,
    wallpaper_abs: Option<&Path>,
) -> Vec<String> {
    let mut applied = Vec::new();
    #[cfg(windows)]
    {
        let Some(local_app_data) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
            return applied;
        };
        let pkgs = local_app_data.join("Packages");
        let Ok(entries) = fs::read_dir(&pkgs) else {
            return applied;
        };
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let name_str = fname.to_string_lossy();
            if !name_str.starts_with("Microsoft.WindowsTerminal") {
                continue;
            }
            let settings_path = entry.path().join("LocalState").join("settings.json");
            if !settings_path.is_file() {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&settings_path) else {
                continue;
            };
            let Ok(mut doc) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };
            let bak = settings_path.with_extension("json.bak");
            if !bak.exists() {
                let _ = fs::copy(&settings_path, &bak);
            }

            let scheme_name = scheme["name"].as_str().unwrap_or("AgentTheme").to_string();
            let schemes = doc
                .as_object_mut()
                .and_then(|o| {
                    o.entry("schemes")
                        .or_insert_with(|| json!([]))
                        .as_array_mut()
                });
            if let Some(arr) = schemes {
                if let Some(pos) = arr
                    .iter()
                    .position(|s| s.get("name").and_then(|n| n.as_str()) == Some(&scheme_name))
                {
                    arr[pos] = scheme.clone();
                } else {
                    arr.push(scheme.clone());
                }
            }

            if let Some(root_obj) = doc.as_object_mut() {
                let profiles = root_obj
                    .entry("profiles")
                    .or_insert_with(|| json!({}))
                    .as_object_mut();
                if let Some(prof_obj) = profiles {
                    let defaults = prof_obj
                        .entry("defaults")
                        .or_insert_with(|| json!({}))
                        .as_object_mut();
                    if let Some(def_obj) = defaults {
                        def_obj.insert("colorScheme".to_string(), json!(scheme_name));
                        def_obj.insert("useAcrylic".to_string(), json!(true));
                        def_obj.insert("opacity".to_string(), json!(88));
                        if let Some(wp) = wallpaper_abs {
                            def_obj.insert(
                                "backgroundImage".to_string(),
                                json!(wp.to_string_lossy().to_string()),
                            );
                            def_obj.insert("backgroundImageOpacity".to_string(), json!(0.28));
                            def_obj.insert(
                                "backgroundImageStretchMode".to_string(),
                                json!("uniformToFill"),
                            );
                        }
                    }
                }
            }

            if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
                if fs::write(&settings_path, pretty).is_ok() {
                    applied.push(format!("Windows Terminal ({})", settings_path.display()));
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (t, scheme, wallpaper_abs);
    }
    applied
}

fn ensure_live_terminal_gif(video_abs: &Path, exports_dir: &Path) -> Option<PathBuf> {
    let stem = video_abs.file_stem()?.to_string_lossy();
    let gif_path = exports_dir.join(format!("{stem}.gif"));
    if gif_path.is_file() {
        return Some(gif_path);
    }
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            &video_abs.to_string_lossy(),
            "-vf",
            "fps=12,scale=960:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer",
            "-loop",
            "0",
            &gif_path.to_string_lossy(),
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    if status.success() && gif_path.is_file() {
        Some(gif_path)
    } else {
        None
    }
}

pub fn export_and_apply(
    paths: &AppPaths,
    preset_name: Option<&str>,
    apply_live: bool,
) -> Result<ExportReport> {
    let t = load_preset(&paths.themes_json, preset_name)?;
    let exports_dir = paths.dist_dir.join("exports");
    fs::create_dir_all(&exports_dir)?;

    let video_abs = resolve_abs_asset(paths, &t.video_rel);
    let live_gif = if apply_live {
        video_abs
            .as_deref()
            .and_then(|v| ensure_live_terminal_gif(v, &exports_dir))
    } else {
        video_abs.as_deref().and_then(|v| {
            let p = exports_dir.join(format!("{}.gif", v.file_stem()?.to_string_lossy()));
            if p.is_file() { Some(p) } else { None }
        })
    };
    let wallpaper_abs = live_gif.or_else(|| resolve_abs_asset(paths, &t.wallpaper_rel));
    let mut generated_files = Vec::new();
    let mut applied_targets = Vec::new();

    // 1. Windows Terminal color scheme
    let wt_scheme = build_windows_terminal_scheme(&t);
    let wt_path = exports_dir.join("windows-terminal-scheme.json");
    fs::write(&wt_path, serde_json::to_string_pretty(&wt_scheme)?)?;
    generated_files.push(wt_path);
    if apply_live {
        applied_targets.extend(apply_windows_terminal(
            &t,
            &wt_scheme,
            wallpaper_abs.as_deref(),
        ));
    }

    // 2. WezTerm Lua theme
    let wp_lua = wallpaper_abs
        .as_ref()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    let wezterm_lua = format!(
        r##"-- Generated by universal-agent-theme for preset: {name}
-- Include in ~/.wezterm.lua:  local theme = dofile("...") ; theme.apply_to_config(config)
local M = {{}}

function M.apply_to_config(config)
  config.colors = {{
    foreground = "{fg}",
    background = "{bg}",
    cursor_bg = "{primary}",
    cursor_border = "{primary}",
    selection_bg = "{secondary}",
    ansi = {{ "#0f111a", "{primary}", "#4ade80", "{secondary}", "#60a5fa", "#c084fc", "#22d3ee", "#e2e8f0" }},
    brights = {{ "#475569", "{primary}", "#86efac", "{secondary}", "#93c5fd", "#d8b4fe", "#67e8f9", "#f8fafc" }},
  }}
  config.window_background_opacity = 0.88
  {bg_line}
end

return M
"##,
        name = t.name,
        fg = t.text_color,
        bg = t.bg_hex,
        primary = t.primary,
        secondary = t.secondary,
        bg_line = if wp_lua.is_empty() {
            "-- No static wallpaper image configured".to_string()
        } else {
            format!(
                "config.window_background_image = \"{wp_lua}\"\n  config.window_background_image_hsb = {{ brightness = 0.25, hue = 1.0, saturation = 1.0 }}"
            )
        }
    );
    let wez_path = exports_dir.join("wezterm_theme.lua");
    fs::write(&wez_path, wezterm_lua)?;
    generated_files.push(wez_path);

    // 3. Alacritty TOML theme
    let alacritty_toml = format!(
        r##"# Generated by universal-agent-theme for preset: {name}
[window]
opacity = 0.88

[colors.primary]
background = "{bg}"
foreground = "{fg}"

[colors.cursor]
text = "{bg}"
cursor = "{primary}"

[colors.normal]
black = "#0f111a"
red = "{primary}"
green = "#4ade80"
yellow = "{secondary}"
blue = "#60a5fa"
magenta = "#c084fc"
cyan = "#22d3ee"
white = "#e2e8f0"
"##,
        name = t.name,
        bg = t.bg_hex,
        fg = t.text_color,
        primary = t.primary,
        secondary = t.secondary,
    );
    let ala_path = exports_dir.join("alacritty_theme.toml");
    fs::write(&ala_path, alacritty_toml)?;
    generated_files.push(ala_path);

    // 4. Starship prompt palette (Terminal AI Agents & Shell)
    let starship_toml = format!(
        r#"# Generated by universal-agent-theme for preset: {name}
# Copy or merge into ~/.config/starship.toml
palette = "agent_theme"

[palettes.agent_theme]
primary = "{primary}"
secondary = "{secondary}"
surface = "{surface}"
background = "{bg}"
text = "{fg}"

[directory]
style = "bold primary"

[git_branch]
style = "bold secondary"

[character]
success_symbol = "[❯](bold primary)"
error_symbol = "[❯](bold red)"
"#,
        name = t.name,
        primary = t.primary,
        secondary = t.secondary,
        surface = t.surface_hex,
        bg = t.bg_hex,
        fg = t.text_color,
    );
    let star_path = exports_dir.join("starship.toml");
    fs::write(&star_path, starship_toml)?;
    generated_files.push(star_path);

    // 5. PowerShell / Terminal AI Agent palette script (PSReadLine + ANSI)
    let ps_script = format!(
        r#"# Generated by universal-agent-theme for preset: {name}
# Dot-source in $PROFILE:  . "{ps_path}"
if (Get-Module -ListAvailable -Name PSReadLine) {{
    Set-PSReadLineOption -Colors @{{
        Command   = '{primary}'
        Parameter = '{secondary}'
        String    = '#86efac'
        Variable  = '#93c5fd'
        Operator  = '{secondary}'
        Comment   = '#64748b'
    }}
}}
Write-Host "[agent-theme] Loaded '{name}' terminal palette ({primary} / {secondary})" -ForegroundColor Cyan
"#,
        name = t.name,
        primary = t.primary,
        secondary = t.secondary,
        ps_path = exports_dir.join("powershell_theme.ps1").display(),
    );
    let ps_path = exports_dir.join("powershell_theme.ps1");
    fs::write(&ps_path, ps_script)?;
    generated_files.push(ps_path);

    // 6. Browser / Web AI UI Userscript (ChatGPT, Claude, Gemini web)
    let media_port = std::env::var("AGY_MEDIA_PORT").unwrap_or_else(|_| "47821".to_string());
    let media_path = if !t.video_rel.is_empty() {
        format!("http://127.0.0.1:{media_port}/{}", t.video_rel.trim_start_matches('/'))
    } else if !t.wallpaper_rel.is_empty() {
        format!("http://127.0.0.1:{media_port}/{}", t.wallpaper_rel.trim_start_matches('/'))
    } else {
        String::new()
    };
    let is_video = !t.video_rel.is_empty();
    let userscript = format!(
        r#"// ==UserScript==
// @name         Universal Agent Theme — {name}
// @namespace    https://github.com/PRIYAGDEV/universal-agent-theme
// @version      1.0.0
// @description  Applies {name} glassmorphism & live wallpaper to ChatGPT, Claude, and Gemini Web UIs
// @match        https://chatgpt.com/*
// @match        https://claude.ai/*
// @match        https://gemini.google.com/*
// @grant        GM_addStyle
// ==/UserScript==

(function () {{
  'use strict';
  const MEDIA_URL = {media_json};
  const IS_VIDEO = {is_video};
  const PRIMARY = {primary_json};
  const BG_HEX = {bg_json};

  if (MEDIA_URL) {{
    const bgLayer = document.createElement(IS_VIDEO ? 'video' : 'img');
    bgLayer.id = 'uat-web-bg';
    if (IS_VIDEO) {{
      bgLayer.src = MEDIA_URL;
      bgLayer.autoplay = true;
      bgLayer.loop = true;
      bgLayer.muted = true;
      bgLayer.playsInline = true;
    }} else {{
      bgLayer.src = MEDIA_URL;
    }}
    Object.assign(bgLayer.style, {{
      position: 'fixed',
      inset: '0',
      width: '100vw',
      height: '100vh',
      objectFit: 'cover',
      zIndex: '-2',
      pointerEvents: 'none',
      opacity: '0.35',
    }});
    document.documentElement.appendChild(bgLayer);
  }}

  const style = document.createElement('style');
  style.textContent = `
    :root {{ --uat-primary: ${{PRIMARY}}; --uat-bg: ${{BG_HEX}}; }}
    body, main {{ background-color: transparent !important; }}
    html {{ background-color: ${{BG_HEX}} !important; }}
    textarea, [contenteditable="true"] {{
      border-color: ${{PRIMARY}}55 !important;
    }}
  `;
  document.head.appendChild(style);
}})();
"#,
        name = t.name,
        media_json = serde_json::to_string(&media_path)?,
        is_video = is_video,
        primary_json = serde_json::to_string(&t.primary)?,
        bg_json = serde_json::to_string(&t.bg_hex)?,
    );
    let us_path = exports_dir.join("web-ai-theme.user.js");
    fs::write(&us_path, userscript)?;
    generated_files.push(us_path);

    // 7. omp (Oh My Pi) coding-agent CLI theme
    let omp_theme = build_omp_theme(&t);
    let omp_slug = theme_slug(&t.name);
    let omp_path = exports_dir.join("omp-theme.json");
    fs::write(&omp_path, serde_json::to_string_pretty(&omp_theme)?)?;
    generated_files.push(omp_path);
    if apply_live {
        applied_targets.extend(apply_omp(&omp_theme, &omp_slug));
    }

    Ok(ExportReport {
        preset_name: t.name,
        exports_dir,
        generated_files,
        applied_targets,
    })
}
