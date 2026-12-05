//! Antigravity CLI (`agy`) Orchestrator bridge (pure std).
//! Created by justadnan.

use crate::json::{escape, extract_str};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Debug, Clone)]
pub struct AgyConfig {
    pub engine: String,
    pub agy_bin: PathBuf,
    pub model: String,
    pub effort: String,
    pub mode: String,
    pub studio_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgyEvent {
    Session { id: String },
    Status { text: String },
    Tool { name: String, detail: String },
    Text { delta: String },
    Done,
    Error { message: String },
}

impl AgyEvent {
    pub fn to_json(&self) -> String {
        match self {
            AgyEvent::Session { id } => format!(r#"{{"type":"session","id":"{}"}}"#, escape(id)),
            AgyEvent::Status { text } => format!(r#"{{"type":"status","text":"{}"}}"#, escape(text)),
            AgyEvent::Tool { name, detail } => format!(
                r#"{{"type":"tool","name":"{}","detail":"{}"}}"#,
                escape(name),
                escape(detail)
            ),
            AgyEvent::Text { delta } => format!(r#"{{"type":"text","delta":"{}"}}"#, escape(delta)),
            AgyEvent::Done => r#"{"type":"done"}"#.to_string(),
            AgyEvent::Error { message } => {
                format!(r#"{{"type":"error","message":"{}"}}"#, escape(message))
            }
        }
    }
}

/// Defensively parse a single NDJSON line from `agy --output-format stream-json`.
pub fn parse_ndjson_line(line: &str) -> Vec<AgyEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return vec![];
    }
    if !trimmed.starts_with('{') {
        return vec![AgyEvent::Text {
            delta: format!("{trimmed}\n"),
        }];
    }

    let mut events = Vec::new();
    if let Some(conv_id) = extract_str(trimmed, "conversation_id")
        .or_else(|| extract_str(trimmed, "session_id"))
        .or_else(|| extract_str(trimmed, "conversationId"))
    {
        if !conv_id.is_empty() {
            events.push(AgyEvent::Session { id: conv_id });
        }
    }

    let kind = extract_str(trimmed, "event")
        .or_else(|| extract_str(trimmed, "type"))
        .unwrap_or_default();
    match kind.as_str() {
        "init" => {
            if let Some(model) = extract_str(trimmed, "model") {
                events.push(AgyEvent::Status {
                    text: format!("Connected: {model}"),
                });
            }
        }
        "step_update" => {
            if let Some(delta) = extract_str(trimmed, "text_delta") {
                if !delta.is_empty() {
                    events.push(AgyEvent::Text { delta });
                }
            } else if let Some(step_type) = extract_str(trimmed, "step_type") {
                if step_type != "user_input" && step_type != "agent_response" {
                    let detail = extract_str(trimmed, "state").unwrap_or_default();
                    events.push(AgyEvent::Tool {
                        name: step_type,
                        detail,
                    });
                }
            }
        }
        "error" => {
            let msg = extract_str(trimmed, "message")
                .unwrap_or_else(|| "Unknown agy error".to_string());
            events.push(AgyEvent::Error { message: msg });
        }
        "tool_use" | "tool_call" => {
            let name = extract_str(trimmed, "name")
                .or_else(|| extract_str(trimmed, "tool"))
                .unwrap_or_else(|| "tool".to_string());
            let detail = extract_str(trimmed, "path")
                .or_else(|| extract_str(trimmed, "command"))
                .unwrap_or_default();
            events.push(AgyEvent::Tool { name, detail });
        }
        "status" | "thinking" => {
            if let Some(text) = extract_str(trimmed, "text")
                .or_else(|| extract_str(trimmed, "status"))
            {
                events.push(AgyEvent::Status { text });
            }
        }
        "assistant" => {
            if let Some(text) = extract_str(trimmed, "text") {
                if !text.is_empty() {
                    events.push(AgyEvent::Text { delta: text });
                }
            }
        }
        "result" => {
            let status = extract_str(trimmed, "status").unwrap_or_default();
            let err = extract_str(trimmed, "error").unwrap_or_default();
            if status == "ERROR" || !err.is_empty() {
                events.push(AgyEvent::Error {
                    message: if err.is_empty() {
                        "agy returned ERROR".to_string()
                    } else {
                        err
                    },
                });
            } else {
                if let Some(text) = extract_str(trimmed, "result")
                    .or_else(|| extract_str(trimmed, "response"))
                {
                    if !text.is_empty() {
                        events.push(AgyEvent::Text { delta: text });
                    }
                }
                events.push(AgyEvent::Done);
            }
        }
        _ => {
            if let Some(delta) = extract_str(trimmed, "delta")
                .or_else(|| extract_str(trimmed, "text"))
                .or_else(|| extract_str(trimmed, "content"))
            {
                if !delta.is_empty() {
                    events.push(AgyEvent::Text { delta });
                }
            }
        }
    }

    events
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRow {
    pub family: String,
    pub window: String,
    pub percent: u8,
    pub reset_at: String,
}

impl UsageRow {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"family":"{}","window":"{}","percent":{},"reset_at":"{}"}}"#,
            escape(&self.family),
            escape(&self.window),
            self.percent,
            escape(&self.reset_at)
        )
    }
}

/// Parse 4-column tab-separated output from `agy usage`.
pub fn parse_usage_output(output: &str) -> Vec<UsageRow> {
    let mut rows = Vec::new();
    for line in output.lines() {
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        if cols.len() < 4 {
            continue;
        }
        let pct = cols[2]
            .trim_end_matches('%')
            .trim()
            .parse::<u8>()
            .unwrap_or(0)
            .min(100);
        rows.push(UsageRow {
            family: cols[0].to_string(),
            window: cols[1].to_string(),
            percent: pct,
            reset_at: cols[3].to_string(),
        });
    }
    rows
}

/// Run `agy usage` and parse remaining 5-hour & weekly quota limits.
pub fn fetch_usage(agy_bin: &Path) -> Vec<UsageRow> {
    let Ok(out) = Command::new(agy_bin).arg("usage").output() else {
        return vec![];
    };
    if !out.status.success() {
        return vec![];
    }
    parse_usage_output(&String::from_utf8_lossy(&out.stdout))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOption {
    pub id: String,
    pub label: String,
}

impl ModelOption {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":"{}","label":"{}"}}"#,
            escape(&self.id),
            escape(&self.label)
        )
    }
}

/// Parse tab-separated `<id>\t<label>` lines from `agy models`, placing Orchestrator options first.
pub fn parse_models_output(output: &str) -> Vec<ModelOption> {
    let mut models = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some((id, label)) = trimmed.split_once('\t') {
            let id = id.trim();
            let label = label.trim();
            if !id.is_empty() && !label.is_empty() {
                models.push(ModelOption {
                    id: id.to_string(),
                    label: label.to_string(),
                });
            }
        }
    }
    models.sort_by_key(|m| {
        if m.label.to_ascii_lowercase().contains("orchestrator") {
            0
        } else {
            1
        }
    });
    models
}

/// Resolve `~/.gemini/antigravity-cli/settings.json`.
pub fn agy_settings_path() -> Option<PathBuf> {
    let home = if cfg!(target_os = "windows") {
        std::env::var("USERPROFILE").ok()
    } else {
        std::env::var("HOME").ok()
    }?;
    Some(
        Path::new(&home)
            .join(".gemini")
            .join("antigravity-cli")
            .join("settings.json"),
    )
}

/// Read `"model"` from `settings.json` if present.
pub fn read_cli_model(settings_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(settings_path).ok()?;
    extract_str(&raw, "model").filter(|s| !s.trim().is_empty())
}

/// Safely update `"model"` in `settings.json` while preserving all other keys.
pub fn write_cli_model(settings_path: &Path, model: &str) -> Result<(), String> {
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create settings dir: {e}"))?;
    }

    let escaped = escape(model);
    let new_entry = format!("\"model\": \"{escaped}\"");

    if !settings_path.is_file() {
        let content = format!("{{\n  {new_entry}\n}}\n");
        return fs::write(settings_path, content)
            .map_err(|e| format!("Failed to write settings.json: {e}"));
    }

    let raw = fs::read_to_string(settings_path)
        .map_err(|e| format!("Failed to read settings.json: {e}"))?;

    let updated = if let Some((start, end)) = find_json_string_field_span(&raw, "model") {
        format!("{}{new_entry}{}", &raw[..start], &raw[end..])
    } else if let Some(brace_pos) = raw.find('{') {
        let after = &raw[brace_pos + 1..];
        let comma = if after.trim_start().starts_with('}') { "" } else { "," };
        format!(
            "{}{{\n  {new_entry}{comma}{}",
            &raw[..brace_pos],
            after
        )
    } else {
        format!("{{\n  {new_entry}\n}}\n")
    };

    fs::write(settings_path, updated).map_err(|e| format!("Failed to save settings.json: {e}"))
}

fn find_json_string_field_span(json: &str, key: &str) -> Option<(usize, usize)> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0;
    while let Some(pos) = json[search_from..].find(&needle) {
        let key_start = search_from + pos;
        let after_key = key_start + needle.len();
        let rest = json[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            let val_part = after_colon.trim_start();
            if let Some(inner) = val_part.strip_prefix('"') {
                let mut escaped = false;
                for (idx, ch) in inner.char_indices() {
                    if escaped {
                        escaped = false;
                        continue;
                    }
                    if ch == '\\' {
                        escaped = true;
                    } else if ch == '"' {
                        let inner_offset = json.len() - inner.len();
                        return Some((key_start, inner_offset + idx + 1));
                    }
                }
            }
        }
        search_from = after_key;
    }
    None
}

/// Query available models from `agy models`, falling back to built-in Orchestrator defaults.
pub fn list_models(agy_bin: &std::path::Path) -> Vec<ModelOption> {
    if let Ok(out) = Command::new(agy_bin).arg("models").output() {
        if out.status.success() {
            let parsed = parse_models_output(&String::from_utf8_lossy(&out.stdout));
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }

    vec![
        ModelOption { id: "gemini-pro-orchestrator-neon".into(), label: "Orchestrator (Neon)".into() },
        ModelOption { id: "gemini-pro-orchestrator".into(), label: "Orchestrator (Carbon)".into() },
        ModelOption { id: "gemini-pro-orchestrator-argon".into(), label: "Orchestrator (Argon)".into() },
        ModelOption { id: "gemini-4-neon-high".into(), label: "Gemini 4 Neon (High)".into() },
        ModelOption { id: "claude-opus-5-5-high".into(), label: "Claude Opus 5.5 (High)".into() },
        ModelOption { id: "claude-sonnet-5-5-high".into(), label: "Claude Sonnet 5.5 (High)".into() },
    ]
}

/// Build CLI arguments for the selected engine (`agy`, `claude`, `codex`, `opencode`)
/// with strict context isolation (only `studio/src` and the active skill directory).
pub fn build_engine_args(
    cfg: &AgyConfig,
    prompt: &str,
    conversation_id: Option<&str>,
    skill_dir: Option<&Path>,
) -> Vec<String> {
    let mut args = Vec::new();
    match cfg.engine.as_str() {
        "claude" => {
            args.extend([
                "-p".into(),
                prompt.into(),
                "--output-format".into(),
                "stream-json".into(),
                "--verbose".into(),
                "--dangerously-skip-permissions".into(),
            ]);
            let src_dir = cfg.studio_dir.join("src");
            if src_dir.is_dir() {
                args.extend(["--add-dir".into(), src_dir.display().to_string()]);
            }
            if let Some(sdir) = skill_dir.filter(|p| p.is_dir()) {
                args.extend(["--add-dir".into(), sdir.display().to_string()]);
            }
            if let Some(cid) = conversation_id.filter(|s| !s.trim().is_empty()) {
                args.extend(["--resume".into(), cid.into()]);
            }
        }
        "codex" => {
            args.extend([
                "exec".into(),
                "--json".into(),
                "--full-auto".into(),
                prompt.into(),
            ]);
        }
        "opencode" => {
            args.extend([
                "run".into(),
                "--format".into(),
                "json".into(),
                prompt.into(),
            ]);
        }
        _ => {
            args.extend([
                "-p".into(),
                prompt.into(),
                "--model".into(),
                cfg.model.clone(),
            ]);
            if !cfg.effort.trim().is_empty() {
                args.extend(["--effort".into(), cfg.effort.clone()]);
            }
            if !cfg.mode.trim().is_empty() {
                args.extend(["--mode".into(), cfg.mode.clone()]);
            }
            args.extend([
                "--output-format".into(),
                "stream-json".into(),
                "--dangerously-skip-permissions".into(),
            ]);
            let src_dir = cfg.studio_dir.join("src");
            if src_dir.is_dir() {
                args.extend(["--add-dir".into(), src_dir.display().to_string()]);
            } else if cfg.studio_dir.is_dir() {
                args.extend(["--add-dir".into(), cfg.studio_dir.display().to_string()]);
            }
            if let Some(sdir) = skill_dir.filter(|p| p.is_dir()) {
                args.extend(["--add-dir".into(), sdir.display().to_string()]);
            }
            if let Some(cid) = conversation_id.filter(|s| !s.trim().is_empty()) {
                args.extend(["--resume".into(), cid.into()]);
            }
        }
    }
    args
}

/// Spawn selected CLI engine in headless mode and stream parsed events over `tx`.
pub fn stream_prompt(
    cfg: AgyConfig,
    prompt: String,
    conversation_id: Option<String>,
    skill_dir: Option<PathBuf>,
    tx: Sender<AgyEvent>,
) {
    let status_msg = if cfg.engine != "agy" {
        format!("Running {}...", cfg.engine)
    } else if cfg.effort.trim().is_empty() {
        format!("Running {}...", cfg.model)
    } else {
        format!("Running {} (effort: {})...", cfg.model, cfg.effort)
    };
    let _ = tx.send(AgyEvent::Status { text: status_msg });

    let args = build_engine_args(
        &cfg,
        &prompt,
        conversation_id.as_deref(),
        skill_dir.as_deref(),
    );

    let mut cmd = Command::new(&cfg.agy_bin);
    let work_dir = if cfg.studio_dir.is_dir() {
        Some(cfg.studio_dir.clone())
    } else {
        std::env::current_dir().ok().filter(|p| p.is_dir())
    };
    if let Some(ref dir) = work_dir {
        cmd.current_dir(dir);
    }
    cmd.args(&args);

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(AgyEvent::Error {
                message: format!(
                    "Failed to spawn agy ({} in {:?}): {e}",
                    cfg.agy_bin.display(),
                    work_dir
                ),
            });
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let stderr_handle = thread::spawn(move || {
        let mut buf = String::new();
        if let Some(err) = stderr {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                if !buf.is_empty() {
                    buf.push('\n');
                }
                buf.push_str(&line);
            }
        }
        buf
    });

    let mut saw_done = false;
    let mut saw_text = false;
    if let Some(out) = stdout {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            for ev in parse_ndjson_line(&line) {
                match &ev {
                    AgyEvent::Text { .. } => {
                        if saw_done || (line.contains(r#""event":"result""#) && saw_text) {
                            continue;
                        }
                        saw_text = true;
                    }
                    AgyEvent::Done => saw_done = true,
                    _ => {}
                }
                if tx.send(ev).is_err() {
                    let _ = child.kill();
                    return;
                }
            }
        }
    }

    let status = child.wait();
    let err_text = stderr_handle.join().unwrap_or_default();

    match status {
        Ok(s) if s.success() => {
            if !saw_done {
                let _ = tx.send(AgyEvent::Done);
            }
        }
        Ok(s) => {
            let msg = if err_text.trim().is_empty() {
                format!("agy exited with status {s}")
            } else {
                err_text.trim().to_string()
            };
            let _ = tx.send(AgyEvent::Error { message: msg });
        }
        Err(e) => {
            let _ = tx.send(AgyEvent::Error {
                message: format!("Failed waiting for agy: {e}"),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_session_and_assistant_text() {
        let line = r#"{"type":"assistant","conversation_id":"conv-123","message":{"content":[{"type":"text","text":"Halo!"}]}}"#;
        let events = parse_ndjson_line(line);
        assert_eq!(
            events,
            vec![
                AgyEvent::Session {
                    id: "conv-123".to_string()
                },
                AgyEvent::Text {
                    delta: "Halo!".to_string()
                }
            ]
        );
    }

    #[test]
    fn parses_tool_call_and_error() {
        let tool_line = r#"{"type":"tool_call","name":"edit_file","args":{"path":"MainVideo.tsx"}}"#;
        let evs = parse_ndjson_line(tool_line);
        assert!(matches!(&evs[0], AgyEvent::Tool { name, .. } if name == "edit_file"));

        let err_line = r#"{"type":"error","message":"Authentication required"}"#;
        let err_evs = parse_ndjson_line(err_line);
        assert_eq!(
            err_evs,
            vec![AgyEvent::Error {
                message: "Authentication required".to_string()
            }]
        );
    }

    #[test]
    fn falls_back_gracefully_for_plain_text() {
        let events = parse_ndjson_line("plain log line");
        assert_eq!(
            events,
            vec![AgyEvent::Text {
                delta: "plain log line\n".to_string()
            }]
        );
    }

    #[test]
    fn parses_agy_models_with_orchestrator_first() {
        let raw = "Fetching available models...\ngemini-4-neon-high\tGemini 4 Neon (High)\ngemini-pro-orchestrator-neon\tOrchestrator (Neon)\n";
        let list = parse_models_output(raw);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].label, "Orchestrator (Neon)");
        assert_eq!(list[1].id, "gemini-4-neon-high");
    }

    #[test]
    fn parses_real_agy_1_5_24_stream_json_events() {
        let init_line = r#"{"event":"init","conversation_id":"2a4ae0de","init":{"model":"Orchestrator (Neon)"}}"#;
        assert_eq!(
            parse_ndjson_line(init_line),
            vec![
                AgyEvent::Session { id: "2a4ae0de".into() },
                AgyEvent::Status { text: "Connected: Orchestrator (Neon)".into() }
            ]
        );

        let delta_line = r#"{"event":"step_update","step_update":{"conversation_id":"2a4ae0de","step_type":"agent_response","text_delta":"OK\n"}}"#;
        assert_eq!(
            parse_ndjson_line(delta_line),
            vec![
                AgyEvent::Session { id: "2a4ae0de".into() },
                AgyEvent::Text { delta: "OK\n".into() }
            ]
        );

        let err_line = r#"{"event":"result","result":{"conversation_id":"","status":"ERROR","response":"","error":"invalid model"}}"#;
        assert_eq!(
            parse_ndjson_line(err_line),
            vec![AgyEvent::Error { message: "invalid model".into() }]
        );
    }

    #[test]
    fn reads_and_writes_cli_model_preserving_other_keys() {
        let tmp = std::env::temp_dir().join(format!("remot2_cfg_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let path = tmp.join("settings.json");

        // 1. Create new file
        write_cli_model(&path, "Orchestrator (Neon)").unwrap();
        assert_eq!(read_cli_model(&path), Some("Orchestrator (Neon)".into()));

        // 2. Update existing while preserving other keys
        fs::write(
            &path,
            "{\n  \"toolPermission\": \"always-proceed\",\n  \"model\": \"Orchestrator (Neon)\",\n  \"verbosity\": \"low\"\n}\n",
        )
        .unwrap();
        write_cli_model(&path, "Gemini 4 Neon (High)").unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains(r#""toolPermission": "always-proceed""#));
        assert!(saved.contains(r#""verbosity": "low""#));
        assert_eq!(read_cli_model(&path), Some("Gemini 4 Neon (High)".into()));

        // 3. Insert when absent
        fs::write(&path, "{\n  \"verbosity\": \"low\"\n}\n").unwrap();
        write_cli_model(&path, "Orchestrator (Carbon)").unwrap();
        assert_eq!(read_cli_model(&path), Some("Orchestrator (Carbon)".into()));
        assert!(fs::read_to_string(&path).unwrap().contains(r#""verbosity": "low""#));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_agy_usage_table() {
        let raw = "\
Gemini Models\tWeekly Limit Remaining\t78%\t2026-12-08T06:17:13Z
Gemini Models\tFive Hour Limit Remaining\t98%\t2026-12-04T20:52:05Z
Claude and GPT models\tWeekly Limit Remaining\t100%\t1970-01-01T00:00:00Z
Claude and GPT models\tFive Hour Limit Remaining\t100%\t1970-01-01T00:00:00Z
";
        let rows = parse_usage_output(raw);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].family, "Gemini Models");
        assert_eq!(rows[0].percent, 78);
        assert_eq!(rows[1].percent, 98);
        assert_eq!(rows[2].family, "Claude and GPT models");
        assert_eq!(rows[2].percent, 100);
    }

    #[test]
    fn builds_engine_args_for_all_four_clis() {
        let mut cfg = AgyConfig {
            engine: "agy".into(),
            agy_bin: PathBuf::from("agy"),
            model: "Orchestrator (Neon)".into(),
            effort: String::new(),
            mode: String::new(),
            studio_dir: PathBuf::from("studio"),
        };
        let agy_args = build_engine_args(&cfg, "hello", Some("c1"), None);
        assert!(agy_args.contains(&"--model".into()));
        assert!(agy_args.contains(&"--resume".into()));

        cfg.engine = "claude".into();
        let claude_args = build_engine_args(&cfg, "hello", None, None);
        assert!(claude_args.contains(&"--verbose".into()));

        cfg.engine = "codex".into();
        let codex_args = build_engine_args(&cfg, "hello", None, None);
        assert_eq!(codex_args, vec!["exec", "--json", "--full-auto", "hello"]);

        cfg.engine = "opencode".into();
        let oc_args = build_engine_args(&cfg, "hello", None, None);
        assert_eq!(oc_args, vec!["run", "--format", "json", "hello"]);
    }
}
