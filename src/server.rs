//! Pure-std HTTP/1.1 + SSE LAN webserver with token authentication and embedded Web UI.
//! Created by justadnan.

use crate::agy::{self, AgyConfig, AgyEvent};
use crate::json::{escape, extract_str};
use crate::remotion::{self, PreviewManager};
use crate::scanner::EnvStatus;
use crate::skills;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, RwLock};
use std::thread;

const INDEX_HTML: &str = include_str!("../web/index.html");

#[derive(Clone)]
pub struct AppState {
    pub env: EnvStatus,
    pub agy_cfg: Arc<RwLock<AgyConfig>>,
    pub base_dir: PathBuf,
    pub skills_dir: PathBuf,
    pub sync_cli: Arc<RwLock<bool>>,
    pub token: String,
    pub lan_ip: String,
    pub port: u16,
    pub preview: Arc<PreviewManager>,
}

struct HttpRequest {
    method: String,
    path: String,
    query_token: Option<String>,
    query_name: Option<String>,
    headers: HashMap<String, String>,
    raw_body: Vec<u8>,
    body: String,
}

/// Validate request token from `X-Auth-Token` header or `?token=` query param.
pub fn is_authorized(
    headers: &HashMap<String, String>,
    query_token: Option<&str>,
    expected: &str,
) -> bool {
    if let Some(h) = headers.get("x-auth-token") {
        if h == expected {
            return true;
        }
    }
    matches!(query_token, Some(q) if q == expected)
}

pub fn serve(listener: TcpListener, state: AppState) {
    for stream in listener.incoming().flatten() {
        let st = state.clone();
        thread::spawn(move || handle_connection(stream, st));
    }
}

fn handle_connection(mut stream: TcpStream, state: AppState) {
    let Some(req) = read_http_request(&mut stream) else {
        return;
    };

    if req.method == "GET" && req.path == "/" {
        write_response(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            INDEX_HTML.as_bytes(),
        );
        return;
    }

    if req.method == "GET" && req.path == "/favicon.jpg" {
        for cand in [
            state.base_dir.join("favicon.jpg"),
            state.base_dir.join("docs").join("favicon.jpg"),
            state.base_dir.join("web").join("favicon.jpg"),
        ] {
            if let Ok(bytes) = std::fs::read(&cand) {
                write_response(&mut stream, "200 OK", "image/jpeg", &bytes);
                return;
            }
        }
        write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        return;
    }

    if !req.path.starts_with("/api/") {
        write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        return;
    }

    if !is_authorized(&req.headers, req.query_token.as_deref(), &state.token) {
        write_response(
            &mut stream,
            "401 Unauthorized",
            "application/json",
            br#"{"error":"Unauthorized"}"#,
        );
        return;
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/status") => {
            let cfg = state.agy_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            let sync_cli = *state.sync_cli.read().unwrap_or_else(|e| e.into_inner());
            let worker_mode = worker_mode_for(&cfg.engine, &cfg.model);
            let body = format!(
                r#"{{"attribution":"Created by justadnan","engine":"{}","engines":{},"model":"{}","effort":"{}","mode":"{}","sync_cli":{},"worker_mode":"{}","node_bin":"{}","browser_detected":{},"deps_installed":{},"agy_logged_in":{},"lan_ip":"{}","port":{},"preview_running":{},"preview_port":{}}}"#,
                escape(&cfg.engine),
                state.env.engines.to_json(),
                escape(&cfg.model),
                escape(&cfg.effort),
                escape(&cfg.mode),
                sync_cli,
                worker_mode,
                escape(&state.env.node_bin.display().to_string()),
                state.env.browser_bin.is_some(),
                state.env.deps_installed,
                state.env.agy_logged_in,
                escape(&state.lan_ip),
                state.port,
                state.preview.is_running(),
                state.preview.port
            );
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", "/api/engines") => {
            let active = state.agy_cfg.read().unwrap_or_else(|e| e.into_inner()).engine.clone();
            let body = format!(
                r#"{{"active":"{}","available":{}}}"#,
                escape(&active),
                state.env.engines.to_json()
            );
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", "/api/props") => {
            let body = remotion::read_props_json(&state.env.studio_dir);
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("POST", "/api/props") => match remotion::write_props_json(&state.env.studio_dir, &req.body) {
            Ok(()) => write_response(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#),
            Err(e) => {
                let body = format!(r#"{{"error":"{}"}}"#, escape(&e));
                write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
            }
        },
        ("GET", "/api/assets") => {
            let items: Vec<String> = remotion::list_assets(&state.env.studio_dir)
                .into_iter()
                .map(|a| a.to_json())
                .collect();
            let body = format!("[{}]", items.join(","));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("POST", "/api/assets") => {
            let raw_name = req.query_name.as_deref().unwrap_or("");
            let Some(clean_name) = remotion::sanitize_asset_filename(raw_name) else {
                write_response(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    br#"{"error":"Invalid or unsupported asset filename"}"#,
                );
                return;
            };
            let public_dir = state.env.studio_dir.join("public");
            let _ = std::fs::create_dir_all(&public_dir);
            let target = public_dir.join(&clean_name);
            if let Err(e) = std::fs::write(&target, &req.raw_body) {
                let body = format!(r#"{{"error":"{}"}}"#, escape(&format!("Save failed: {e}")));
                write_response(&mut stream, "500 Internal Server Error", "application/json", body.as_bytes());
                return;
            }
            let body = format!(r#"{{"name":"{}","url":"public/{}"}}"#, escape(&clean_name), escape(&clean_name));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("POST", "/api/undo") => {
            match remotion::restore_studio_src(&state.env.studio_dir, &state.env.backup_dir) {
                Ok(()) => write_response(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#),
                Err(e) => {
                    let body = format!(r#"{{"error":"{}"}}"#, escape(&e));
                    write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
                }
            }
        }
        ("GET", "/api/skills") => {
            let items: Vec<String> = skills::list_skills(&state.skills_dir)
                .into_iter()
                .map(|s| s.to_json())
                .collect();
            let body = format!("[{}]", items.join(","));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", "/api/models") => {
            let cfg = state.agy_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if cfg.engine != "agy" {
                write_response(&mut stream, "200 OK", "application/json", b"[]");
                return;
            }
            let items: Vec<String> = agy::list_models(&cfg.agy_bin)
                .into_iter()
                .map(|m| m.to_json())
                .collect();
            let body = format!("[{}]", items.join(","));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", "/api/usage") => {
            let cfg = state.agy_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if cfg.engine != "agy" {
                write_response(&mut stream, "200 OK", "application/json", b"[]");
                return;
            }
            let items: Vec<String> = agy::fetch_usage(&cfg.agy_bin)
                .into_iter()
                .map(|u| u.to_json())
                .collect();
            let body = format!("[{}]", items.join(","));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("POST", "/api/config") => {
            let new_engine = extract_str(&req.body, "engine").filter(|s| !s.trim().is_empty());
            let new_model = extract_str(&req.body, "model").filter(|s| !s.trim().is_empty());
            let new_effort = extract_str(&req.body, "effort").filter(|s| !s.trim().is_empty());
            let new_sync = parse_json_bool(&req.body, "sync_cli");

            if let Some(s) = new_sync {
                *state.sync_cli.write().unwrap_or_else(|e| e.into_inner()) = s;
            }
            let sync_cli = *state.sync_cli.read().unwrap_or_else(|e| e.into_inner());

            let mut cfg = state.agy_cfg.write().unwrap_or_else(|e| e.into_inner());
            if let Some(eng) = new_engine {
                if let Some(bin) = state.env.engines.by_name(&eng) {
                    cfg.engine = eng;
                    cfg.agy_bin = bin.clone();
                } else {
                    let body = format!(r#"{{"error":"Engine {} belum terpasang"}}"#, escape(&eng));
                    write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
                    return;
                }
            }
            if let Some(m) = new_model {
                cfg.model = m;
                if sync_cli && cfg.engine == "agy" {
                    if let Some(spath) = agy::agy_settings_path() {
                        let _ = agy::write_cli_model(&spath, &cfg.model);
                    }
                }
            }
            if let Some(e) = new_effort {
                cfg.effort = e;
            }
            let worker_mode = worker_mode_for(&cfg.engine, &cfg.model);
            let body = format!(
                r#"{{"engine":"{}","model":"{}","effort":"{}","mode":"{}","sync_cli":{},"worker_mode":"{}"}}"#,
                escape(&cfg.engine),
                escape(&cfg.model),
                escape(&cfg.effort),
                escape(&cfg.mode),
                sync_cli,
                worker_mode
            );
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("POST", "/api/chat") => {
            let raw_prompt = extract_str(&req.body, "prompt").unwrap_or_default();
            let conversation_id = extract_str(&req.body, "conversation_id");
            let skill_id = extract_str(&req.body, "skill").filter(|s| !s.trim().is_empty());
            if raw_prompt.trim().is_empty() {
                write_response(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    br#"{"error":"Empty prompt"}"#,
                );
                return;
            }

            let _ = remotion::backup_studio_src(&state.env.studio_dir, &state.env.backup_dir);

            let mut prompt = raw_prompt;
            let mut active_skill_dir = None;
            if let Some(sid) = skill_id {
                if let Some(sk) = skills::find_skill(&state.skills_dir, &sid) {
                    prompt = format!(
                        "[Skill aktif: {}] Baca dan ikuti panduan di \"{}\" sebelum mengedit proyek.\n\n{}",
                        sk.name,
                        sk.entry_path.display(),
                        prompt
                    );
                    // Context isolation: only grant access to the single selected skill directory.
                    active_skill_dir = sk.entry_path.parent().map(PathBuf::from);
                }
            }

            let (tx, rx) = mpsc::channel::<AgyEvent>();
            let cfg = state.agy_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            thread::spawn(move || agy::stream_prompt(cfg, prompt, conversation_id, active_skill_dir, tx));

            if write_sse_headers(&mut stream).is_err() {
                return;
            }
            for ev in rx {
                let line = format!("data: {}\n\n", ev.to_json());
                if stream.write_all(line.as_bytes()).is_err() || stream.flush().is_err() {
                    break;
                }
            }
        }
        ("POST", "/api/preview/start") => match state.preview.start(&state.env) {
            Ok(port) => {
                let body = format!(r#"{{"running":true,"port":{port}}}"#);
                write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
            }
            Err(e) => {
                let body = format!(r#"{{"error":"{}"}}"#, escape(&e));
                write_response(
                    &mut stream,
                    "500 Internal Server Error",
                    "application/json",
                    body.as_bytes(),
                );
            }
        },
        ("POST", "/api/preview/stop") => {
            state.preview.stop();
            write_response(
                &mut stream,
                "200 OK",
                "application/json",
                br#"{"running":false}"#,
            );
        }
        ("POST", "/api/render") => {
            let comp = extract_str(&req.body, "composition_id")
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "MainVideo".to_string());
            let out_raw = extract_str(&req.body, "output_name");
            let output_name = remotion::sanitize_mp4_name(out_raw.as_deref());

            let (tx, rx) = mpsc::channel::<String>();
            let env = state.env.clone();
            thread::spawn(move || remotion::render_video(env, comp, output_name, tx));

            if write_sse_headers(&mut stream).is_err() {
                return;
            }
            for line in rx {
                let payload = format!("data: {line}\n\n");
                if stream.write_all(payload.as_bytes()).is_err() || stream.flush().is_err() {
                    break;
                }
            }
        }
        ("GET", "/api/projects") => {
            let items: Vec<String> = remotion::list_projects(&state.env.projects_dir)
                .into_iter()
                .map(|p| p.to_json())
                .collect();
            let body = format!("[{}]", items.join(","));
            write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", path) if path.starts_with("/api/projects/") => {
            let file = &path["/api/projects/".len()..];
            if !remotion::is_safe_mp4_filename(file) {
                write_response(&mut stream, "400 Bad Request", "text/plain", b"Invalid filename");
                return;
            }
            let full = state.env.projects_dir.join(file);
            let Ok(bytes) = std::fs::read(&full) else {
                write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
                return;
            };
            serve_mp4_with_range(&mut stream, &bytes, req.headers.get("range").map(String::as_str));
        }
        _ => {
            write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        }
    }
}

fn worker_mode_for(engine: &str, model: &str) -> &'static str {
    if engine != "agy" {
        "direct"
    } else if model.to_ascii_lowercase().contains("orchestrator") {
        "auto"
    } else {
        "direct"
    }
}

/// Extract a boolean literal (`true` / `false`) for `"key": true|false` in JSON.
pub fn parse_json_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let rest = json[pos + needle.len()..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn read_http_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
    }

    let head_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();

    let (path, query_token, query_name) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query_param(q, "token"), parse_query_param(q, "name")),
        None => (target, None, None),
    };

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let max_body = if path == "/api/assets" { 25 * 1024 * 1024 } else { 1024 * 1024 };
    let content_len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(max_body);

    let mut body_bytes = buf[header_end..].to_vec();
    while body_bytes.len() < content_len {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body_bytes.extend_from_slice(&tmp[..n]);
    }
    body_bytes.truncate(content_len);

    let body = if path == "/api/assets" {
        String::new()
    } else {
        String::from_utf8_lossy(&body_bytes).to_string()
    };

    Some(HttpRequest {
        method,
        path,
        query_token,
        query_name,
        headers,
        raw_body: body_bytes,
        body,
    })
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key && !v.is_empty() {
                return Some(percent_decode(v));
            }
        }
    }
    None
}

fn write_sse_headers(stream: &mut TcpStream) -> std::io::Result<()> {
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
    stream.write_all(head.as_bytes())?;
    stream.flush()
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn serve_mp4_with_range(stream: &mut TcpStream, bytes: &[u8], range_header: Option<&str>) {
    let total = bytes.len();
    if let Some(range) = range_header.and_then(|r| r.strip_prefix("bytes=")) {
        if let Some((start_s, end_s)) = range.split_once('-') {
            let start = start_s.parse::<usize>().unwrap_or(0).min(total.saturating_sub(1));
            let end = end_s
                .parse::<usize>()
                .ok()
                .map(|e| e.min(total.saturating_sub(1)))
                .unwrap_or_else(|| total.saturating_sub(1));
            if start <= end && total > 0 {
                let slice = &bytes[start..=end];
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    slice.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(slice);
                let _ = stream.flush();
                return;
            }
        }
    }

    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(bytes);
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_token_from_header_or_query() {
        let mut headers = HashMap::new();
        assert!(!is_authorized(&headers, None, "secret123"));
        assert!(!is_authorized(&headers, Some("wrong"), "secret123"));
        assert!(is_authorized(&headers, Some("secret123"), "secret123"));

        headers.insert("x-auth-token".to_string(), "secret123".to_string());
        assert!(is_authorized(&headers, None, "secret123"));
    }

    #[test]
    fn parses_boolean_sync_cli_field() {
        assert_eq!(parse_json_bool(r#"{"sync_cli": true}"#, "sync_cli"), Some(true));
        assert_eq!(parse_json_bool(r#"{"model":"x","sync_cli":false}"#, "sync_cli"), Some(false));
        assert_eq!(parse_json_bool(r#"{"model":"x"}"#, "sync_cli"), None);
    }

    #[test]
    fn percent_decodes_query_filenames() {
        assert_eq!(percent_decode("logo%20klien.png"), "logo klien.png");
        assert_eq!(percent_decode("a+b%2B1.mp3"), "a b+1.mp3");
    }
}
