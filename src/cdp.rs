use crate::paths::discover_all_port_infos;
use crate::ws::{WsClient, WsEvent};
use crate::Result;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Deserialize)]
pub struct CdpTarget {
    pub id: String,
    #[serde(rename = "type", default)]
    pub target_type: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "webSocketDebuggerUrl", default)]
    pub web_socket_debugger_url: String,
}

#[derive(Debug, Clone)]
pub struct VerifyOutcome {
    pub ports: Vec<u16>,
    pub results: Vec<Value>,
    pub themed_count: usize,
    pub total_count: usize,
    pub has_live_blur: bool,
    pub has_has_selector: bool,
}

pub const INSPECT_EXPR: &str = r#"(() => {
    const styleEl = document.getElementById('antigravity-custom-theme-active');
    const shellEl = document.querySelector('.agy-shell');
    const mainGrid = document.querySelector('div.flex.h-full.flex-col.overflow-hidden.relative > div.flex.flex-1.flex-row.overflow-hidden.relative');
    const projPill = document.querySelector('[data-testid="project-selector-trigger"]');
    const envPill = document.querySelector('[aria-label="Select Environment"]');
    const scrollers = Array.from(document.querySelectorAll('.overflow-y-auto, [data-main-content-body], [data-side-panel-body]'));
    const liveBlurScrollers = scrollers.filter((el) => /blur\(/i.test(getComputedStyle(el).backdropFilter || ''));
    const shellBackdrop = shellEl ? (getComputedStyle(shellEl).backdropFilter || 'none') : 'none';
    const hasLiveBlurRule = /blur\(/i.test(shellBackdrop) || liveBlurScrollers.length > 0;
    const styleBytes = styleEl ? styleEl.textContent.length : 0;
    const hasSelectorCount = styleEl ? (styleEl.textContent.match(/:has\(/g) || []).length : 0;
    const styleHasLiveBlur = styleEl ? /backdrop-filter\s*:\s*(?!none\b)[^;]*blur\(/i.test(styleEl.textContent) : false;
    const modalEl = document.getElementById('agy-custom-theme-modal-backdrop');
    const modalHasLiveBlur = modalEl ? /blur\(/i.test(getComputedStyle(modalEl).backdropFilter || '') : false;
    return {
        url: location.href,
        host: window.__AGY_HOST__ || 'antigravity',
        viewport: { width: window.innerWidth, height: window.innerHeight },
        themeActive: Boolean(styleEl) || document.documentElement.dataset.agyGenericTheme === '1',
        activeTheme: localStorage.getItem('agy_theme_v3') || null,
        shellFound: Boolean(shellEl),
        shellBgImagePresent: shellEl ? getComputedStyle(shellEl).backgroundImage !== 'none' : false,
        hasBrowserHole: document.body.dataset.hasBrowserHole || null,
        shellHoleActive: shellEl ? shellEl.getAttribute('data-agy-hole-active') : null,
        mainGridFound: Boolean(mainGrid),
        projectPillBg: projPill ? getComputedStyle(projPill).backgroundColor : null,
        envPillBg: envPill ? getComputedStyle(envPill).backgroundColor : null,
        scrollerCount: scrollers.length,
        liveBlurScrollerCount: liveBlurScrollers.length,
        hasLiveBlurRule,
        styleBytes,
        hasSelectorCount,
        styleHasLiveBlur,
        modalHasLiveBlur,
        settingsTriggerPresent: Boolean(document.getElementById('agy-custom-theme-sidebar-btn')),
        composerPresent: Boolean(document.querySelector('.surface-composer, div.relative.flex.flex-col.rounded-lg.border')),
    };
})()"#;

pub const REMOVE_THEME_EXPR: &str =
    "window.__ANTIGRAVITY_REMOVE_CUSTOM_THEME__ && window.__ANTIGRAVITY_REMOVE_CUSTOM_THEME__();";

/// Zero-dependency HTTP/1.1 GET for local CDP endpoints (`http://127.0.0.1:<port>/json`).
pub fn fetch_targets(port: u16, timeout: Duration) -> Result<Vec<CdpTarget>> {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    let _ = stream.set_nodelay(true);

    let req = format!(
        "GET /json HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes())?;

    let mut raw = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Err("CDP /json closed before HTTP headers completed".into());
        }
        raw.extend_from_slice(&tmp[..n]);
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if raw.len() > 64 * 1024 {
            return Err("CDP /json HTTP response headers too large".into());
        }
    };

    let headers = String::from_utf8_lossy(&raw[..header_end]).into_owned();
    let status_line = headers.lines().next().unwrap_or("");
    if !status_line.contains(" 200") {
        return Err(format!("CDP /json returned non-200 status: {status_line}").into());
    }

    let content_length: Option<usize> = headers.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-length") {
            v.trim().parse::<usize>().ok()
        } else {
            None
        }
    });

    let is_chunked = headers.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("transfer-encoding:") && lower.contains("chunked")
    });

    let body_start = header_end + 4;
    let body_bytes = if let Some(expected_len) = content_length {
        let mut body = Vec::with_capacity(expected_len);
        let already = &raw[body_start..];
        let take = already.len().min(expected_len);
        body.extend_from_slice(&already[..take]);
        if body.len() < expected_len {
            let cur = body.len();
            body.resize(expected_len, 0);
            stream.read_exact(&mut body[cur..])?;
        }
        body
    } else if is_chunked {
        let mut chunk_buf = raw[body_start..].to_vec();
        while !chunk_buf.windows(5).any(|w| w == b"0\r\n\r\n") {
            let n = stream.read(&mut tmp)?;
            if n == 0 {
                break;
            }
            chunk_buf.extend_from_slice(&tmp[..n]);
        }
        decode_chunked(&chunk_buf)?
    } else {
        let mut body = raw[body_start..].to_vec();
        let _ = stream.read_to_end(&mut body);
        body
    };

    let targets: Vec<CdpTarget> = serde_json::from_slice(&body_bytes)?;
    Ok(targets)
}

pub fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    loop {
        let crlf = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("Invalid chunked encoding: missing chunk size CRLF")?;
        let size_str = std::str::from_utf8(&data[..crlf])?
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        let chunk_len = usize::from_str_radix(size_str, 16)?;
        data = &data[crlf + 2..];
        if chunk_len == 0 {
            break;
        }
        if data.len() < chunk_len + 2 {
            return Err("Invalid chunked encoding: truncated chunk".into());
        }
        out.extend_from_slice(&data[..chunk_len]);
        data = &data[chunk_len + 2..];
    }
    Ok(out)
}

/// Electron agent hosts the daemon can attach to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    Antigravity,
    VsCode,
    Cursor,
    Windsurf,
    Kiro,
    Trae,
    VSCodium,
    Claude,
    Other,
}

impl HostKind {
    pub fn as_str(self) -> &'static str {
        match self {
            HostKind::Antigravity => "antigravity",
            HostKind::VsCode => "vscode",
            HostKind::Cursor => "cursor",
            HostKind::Windsurf => "windsurf",
            HostKind::Kiro => "kiro",
            HostKind::Trae => "trae",
            HostKind::VSCodium => "vscodium",
            HostKind::Claude => "claude",
            HostKind::Other => "other",
        }
    }

    pub fn is_vscode_family(self) -> bool {
        matches!(
            self,
            HostKind::VsCode
                | HostKind::Cursor
                | HostKind::Windsurf
                | HostKind::Kiro
                | HostKind::Trae
                | HostKind::VSCodium
        )
    }

    /// Host identity from a `DevToolsActivePort` path (`.../Cursor/DevToolsActivePort`).
    pub fn from_port_file(path: &Path) -> Option<HostKind> {
        for comp in path.components() {
            let name = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
            let hit = match name.as_str() {
                "antigravity" => Some(HostKind::Antigravity),
                "code" | "code - insiders" => Some(HostKind::VsCode),
                "cursor" => Some(HostKind::Cursor),
                "windsurf" => Some(HostKind::Windsurf),
                "kiro" => Some(HostKind::Kiro),
                "trae" => Some(HostKind::Trae),
                "vscodium" => Some(HostKind::VSCodium),
                "claude" => Some(HostKind::Claude),
                _ => None,
            };
            if hit.is_some() {
                return hit;
            }
        }
        None
    }
}

/// Classifies a page target, rejecting dev servers, DevTools, extension and data pages.
pub fn classify_target(t: &CdpTarget, hint: Option<HostKind>) -> Option<HostKind> {
    if t.target_type != "page" || t.web_socket_debugger_url.is_empty() {
        return None;
    }
    let url = t.url.as_str();
    if url.starts_with("devtools://")
        || url.starts_with("chrome-extension://")
        || url.starts_with("data:")
    {
        return None;
    }
    // VS Code and its derivatives serve the workbench from a custom scheme; extension
    // webviews and settings pages share it, so only the workbench renderer is attached.
    if url.starts_with("vscode-file://") {
        if url.contains("workbench") {
            return Some(hint.filter(|h| h.is_vscode_family()).unwrap_or(HostKind::VsCode));
        }
        return None;
    }
    // Packaged Electron apps (desktop agents) load from `app://`; only trust them once the
    // port file identified a supported host.
    if url.starts_with("app://") {
        return hint.filter(|h| *h != HostKind::Antigravity);
    }
    // Claude Desktop's renderer can be served from its web origin.
    if url.starts_with("https://claude.ai") {
        return Some(hint.unwrap_or(HostKind::Claude));
    }
    // Antigravity serves its workbench over loopback HTTPS; plain `http://127.0.0.1:*`
    // dev servers never qualify.
    let loopback_https = url.starts_with("https://127.0.0.1:")
        || url.starts_with("https://127.0.0.1/")
        || url.starts_with("https://localhost:")
        || url.starts_with("https://localhost/");
    if loopback_https {
        let title = t.title.to_ascii_lowercase();
        if hint == Some(HostKind::Antigravity)
            || title.contains("antigravity")
            || url.contains("workbench")
            || url.contains("launchpad")
        {
            return Some(HostKind::Antigravity);
        }
        return None;
    }
    None
}

pub fn filter_supported_pages(targets: Vec<CdpTarget>, hint: Option<HostKind>) -> Vec<CdpTarget> {
    targets
        .into_iter()
        .filter(|t| classify_target(t, hint).is_some())
        .collect()
}

pub fn connect_ws(ws_url: &str, read_timeout: Duration) -> Result<WsClient> {
    WsClient::connect(ws_url, read_timeout)
}

pub fn evaluate_once(
    ws_url: &str,
    expression: &str,
    return_by_value: bool,
    await_promise: bool,
    timeout: Duration,
) -> Result<Value> {
    let mut ws = connect_ws(ws_url, Duration::from_millis(250))?;
    let payload = json!({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": {
            "expression": expression,
            "returnByValue": return_by_value,
            "awaitPromise": await_promise,
        }
    });
    ws.send_text(&payload.to_string())?;

    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match ws.read_event()? {
            WsEvent::Text(txt) => {
                if let Ok(msg) = serde_json::from_str::<Value>(&txt) {
                    if msg.get("id").and_then(Value::as_u64) == Some(1) {
                        ws.close();
                        if let Some(err) = msg.get("error") {
                            let err_msg = err
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or("CDP error");
                            return Err(err_msg.into());
                        }
                        if let Some(ex) = msg.pointer("/result/exceptionDetails") {
                            let text = ex
                                .get("text")
                                .and_then(Value::as_str)
                                .unwrap_or("Runtime exception");
                            return Err(text.into());
                        }
                        return Ok(msg
                            .pointer("/result/result/value")
                            .cloned()
                            .unwrap_or(Value::Null));
                    }
                }
            }
            WsEvent::Ping(data) => {
                let _ = ws.send_pong(&data);
            }
            WsEvent::Close => break,
            WsEvent::Timeout | WsEvent::Binary(_) | WsEvent::Pong(_) => continue,
        }
    }

    ws.close();
    Err("CDP evaluation timeout".into())
}

pub fn verify_live() -> Result<VerifyOutcome> {
    let infos = discover_all_port_infos();
    if infos.is_empty() {
        return Err(format!(
            "DevToolsActivePort not found at: {}",
            crate::paths::resolve_port_file().display()
        )
        .into());
    }

    let mut results: Vec<Value> = Vec::new();
    let mut ports: Vec<u16> = Vec::new();
    let mut themed_count = 0usize;
    let mut total_count = 0usize;
    let mut has_live_blur = false;
    let mut has_has_selector = false;

    for info in &infos {
        let hint = HostKind::from_port_file(&info.port_file);
        let Ok(targets) = fetch_targets(info.port, Duration::from_millis(2500)) else {
            continue;
        };
        let pages = filter_supported_pages(targets, hint);
        if pages.is_empty() {
            continue;
        }
        ports.push(info.port);
        total_count += pages.len();

        for page in &pages {
            let mut report = evaluate_once(
                &page.web_socket_debugger_url,
                INSPECT_EXPR,
                true,
                true,
                Duration::from_secs(4),
            )?;
            let active = report
                .get("themeActive")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let live_blur = report
                .get("hasLiveBlurRule")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                || report
                    .get("styleHasLiveBlur")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                || report
                    .get("modalHasLiveBlur")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            let has_count = report
                .get("hasSelectorCount")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if active {
                themed_count += 1;
                if live_blur {
                    has_live_blur = true;
                }
                if has_count > 0 {
                    has_has_selector = true;
                }
            }
            if let Some(obj) = report.as_object_mut() {
                obj.insert("id".into(), Value::String(page.id.clone()));
                obj.insert("title".into(), Value::String(page.title.clone()));
                obj.insert(
                    "host".into(),
                    Value::String(
                        classify_target(page, hint)
                            .map(HostKind::as_str)
                            .unwrap_or("other")
                            .to_string(),
                    ),
                );
            }
            results.push(report);
        }
    }

    if results.is_empty() {
        return Err(
            "No supported CDP page targets found for Antigravity, VS Code, Cursor, Windsurf, Kiro, Trae or VSCodium."
                .into(),
        );
    }

    Ok(VerifyOutcome {
        ports,
        results,
        themed_count,
        total_count,
        has_live_blur,
        has_has_selector,
    })
}

pub fn cleanup_open_pages() -> Result<usize> {
    let mut cleared = 0usize;
    for info in discover_all_port_infos() {
        let hint = HostKind::from_port_file(&info.port_file);
        let Ok(targets) = fetch_targets(info.port, Duration::from_millis(2000)) else {
            continue;
        };
        for page in filter_supported_pages(targets, hint) {
            if evaluate_once(
                &page.web_socket_debugger_url,
                REMOVE_THEME_EXPR,
                false,
                false,
                Duration::from_millis(2500),
            )
            .is_ok()
            {
                cleared += 1;
            }
        }
    }
    Ok(cleared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ws::compute_accept_key;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn filters_supported_hosts_and_rejects_dev_servers() {
        let page = |id: &str, title: &str, url: &str| CdpTarget {
            id: id.into(),
            target_type: "page".into(),
            title: title.into(),
            url: url.into(),
            web_socket_debugger_url: format!("ws://127.0.0.1:9000/devtools/page/{id}"),
        };
        let targets = vec![
            page("1", "Antigravity", "https://127.0.0.1:53265/"),
            page("2", "DevServer8787", "http://127.0.0.1:8787/projection"),
            page("3", "DevServerWorkbench", "http://127.0.0.1:8789/workbench"),
            page("4", "DevTools", "devtools://devtools/bundled/inspector.html"),
            page("5", "Workbench", "vscode-file://vscode-app/workbench.html"),
            page("6", "Extension", "vscode-file://vscode-app/extensions/gallery.html"),
            page("7", "AnonymousLoopback", "https://127.0.0.1:9999/settings"),
        ];

        let filtered = filter_supported_pages(targets.clone(), None);
        let ids: Vec<&str> = filtered.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["1", "5"]);

        // A port-file hint identifies the concrete VS Code-family host.
        assert_eq!(
            classify_target(&targets[4], Some(HostKind::Cursor)),
            Some(HostKind::Cursor)
        );
        assert_eq!(
            classify_target(&targets[0], Some(HostKind::Antigravity)),
            Some(HostKind::Antigravity)
        );
        assert_eq!(
            classify_target(&targets[2], Some(HostKind::Antigravity)),
            None
        );
    }

    #[test]
    fn derives_host_from_port_file_paths() {
        let host = |p: &str| HostKind::from_port_file(Path::new(p));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Antigravity/DevToolsActivePort"), Some(HostKind::Antigravity));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Code/DevToolsActivePort"), Some(HostKind::VsCode));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Cursor/DevToolsActivePort"), Some(HostKind::Cursor));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Windsurf/DevToolsActivePort"), Some(HostKind::Windsurf));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Kiro/DevToolsActivePort"), Some(HostKind::Kiro));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Trae/DevToolsActivePort"), Some(HostKind::Trae));
        assert_eq!(host("C:/Users/me/AppData/Roaming/VSCodium/DevToolsActivePort"), Some(HostKind::VSCodium));
        assert_eq!(host("C:/Users/me/AppData/Roaming/Claude/DevToolsActivePort"), Some(HostKind::Claude));
        assert_eq!(host("C:/tmp/DevToolsActivePort"), None);
    }

    #[test]
    fn decodes_chunked_body() {
        let raw = b"4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n";
        assert_eq!(decode_chunked(raw).unwrap(), b"Wikipedia");
    }

    #[test]
    fn loopback_fetch_targets_and_evaluate_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        let srv = thread::spawn(move || {
            // 1. Handle GET /json
            {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 512];
                let _ = s.read(&mut buf);
                let body = format!(
                    r#"[{{"id":"p1","type":"page","title":"AGY","url":"https://127.0.0.1:53265/","webSocketDebuggerUrl":"ws://127.0.0.1:{port}/devtools/page/p1"}}]"#
                );
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                s.write_all(resp.as_bytes()).unwrap();
            }
            // 2. Handle WS Runtime.evaluate
            {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 1024];
                let n = s.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]);
                let key = req
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.trim().eq_ignore_ascii_case("sec-websocket-key").then(|| v.trim().to_string())
                    })
                    .unwrap();
                let accept = compute_accept_key(&key);
                s.write_all(
                    format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").as_bytes(),
                ).unwrap();

                let mut h = [0u8; 2];
                s.read_exact(&mut h).unwrap();
                let len7 = (h[1] & 0x7F) as usize;
                let len = if len7 == 126 {
                    let mut ext = [0u8; 2];
                    s.read_exact(&mut ext).unwrap();
                    u16::from_be_bytes(ext) as usize
                } else {
                    len7
                };
                let mut mask = [0u8; 4];
                s.read_exact(&mut mask).unwrap();
                let mut data = vec![0u8; len];
                s.read_exact(&mut data).unwrap();

                let reply = br#"{"id":1,"result":{"result":{"value":{"ok":true}}}}"#;
                let mut frame = vec![0x81, reply.len() as u8];
                frame.extend_from_slice(reply);
                s.write_all(&frame).unwrap();
            }
        });

        let targets = fetch_targets(port, Duration::from_secs(2)).unwrap();
        assert_eq!(targets.len(), 1);
        let val = evaluate_once(
            &targets[0].web_socket_debugger_url,
            "({ok:true})",
            true,
            false,
            Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(val.get("ok"), Some(&Value::Bool(true)));
        srv.join().unwrap();
    }
}
