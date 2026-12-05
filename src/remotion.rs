//! Remotion render & on-demand studio preview manager (pure std).
//! Created by justadnan.

use crate::json::escape;
use crate::scanner::EnvStatus;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::thread;

#[derive(Debug, Clone)]
pub struct ProjectFile {
    pub name: String,
    pub size_bytes: u64,
    pub url: String,
}

impl ProjectFile {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"name":"{}","size_bytes":{},"url":"{}"}}"#,
            escape(&self.name),
            self.size_bytes,
            escape(&self.url)
        )
    }
}

#[derive(Debug)]
pub struct PreviewManager {
    child: Mutex<Option<Child>>,
    pub port: u16,
}

impl PreviewManager {
    pub fn new(port: u16) -> Self {
        Self {
            child: Mutex::new(None),
            port,
        }
    }

    pub fn is_running(&self) -> bool {
        let mut guard = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => return true,
                _ => *guard = None,
            }
        }
        false
    }

    pub fn start(&self, env: &EnvStatus) -> Result<u16, String> {
        if self.is_running() {
            return Ok(self.port);
        }

        let cli_js = remotion_cli_js(&env.studio_dir)?;
        let mut cmd = Command::new(&env.node_bin);
        cmd.arg(&cli_js)
            .arg("studio")
            .arg("--port")
            .arg(self.port.to_string())
            .arg("--no-open")
            .current_dir(&env.studio_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start Remotion Studio: {e}"))?;

        let addr: std::net::SocketAddr = ([127, 0, 0, 1], self.port).into();
        for _ in 0..32 {
            if std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(150)).is_ok() {
                break;
            }
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("Remotion Studio exited early with {status}"));
            }
            thread::sleep(std::time::Duration::from_millis(250));
        }

        *self.child.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
        Ok(self.port)
    }

    pub fn stop(&self) {
        let mut guard = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn remotion_cli_js(studio_dir: &Path) -> Result<PathBuf, String> {
    let p = studio_dir
        .join("node_modules")
        .join("@remotion")
        .join("cli")
        .join("remotion-cli.js");
    if p.is_file() {
        Ok(p)
    } else {
        Err("Remotion CLI not found in studio/node_modules. Run launcher without --check-only first.".to_string())
    }
}

/// Sanitize user-provided video filename and ensure `.mp4` extension without path traversal.
pub fn sanitize_mp4_name(raw: Option<&str>) -> String {
    let trimmed = raw.unwrap_or("output").trim();
    let base = trimmed.strip_suffix(".mp4").unwrap_or(trimmed);

    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();

    let stem = if clean.is_empty() { "output" } else { &clean };
    format!("{stem}.mp4")
}

/// Validate a filename for `/api/projects/:file` download/playback.
pub fn is_safe_mp4_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name.ends_with(".mp4")
}

pub fn list_projects(projects_dir: &Path) -> Vec<ProjectFile> {
    let Ok(entries) = std::fs::read_dir(projects_dir) else {
        return vec![];
    };
    let mut files: Vec<ProjectFile> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            if !is_safe_mp4_filename(&name) {
                return None;
            }
            let size_bytes = e.metadata().ok()?.len();
            Some(ProjectFile {
                url: format!("/api/projects/{name}"),
                name,
                size_bytes,
            })
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

/// Sanitize uploaded asset filename and allow safe media extensions only.
pub fn sanitize_asset_filename(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return None;
    }
    let clean: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let lower = clean.to_ascii_lowercase();
    let allowed = [".png", ".jpg", ".jpeg", ".webp", ".svg", ".gif", ".mp3", ".wav", ".m4a", ".mp4", ".webm"];
    if allowed.iter().any(|ext| lower.ends_with(ext)) {
        Some(clean)
    } else {
        None
    }
}

pub fn list_assets(studio_dir: &Path) -> Vec<ProjectFile> {
    let public_dir = studio_dir.join("public");
    let Ok(entries) = fs::read_dir(&public_dir) else {
        return vec![];
    };
    let mut files: Vec<ProjectFile> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file() {
                return None;
            }
            let name = p.file_name()?.to_str()?.to_string();
            let size_bytes = e.metadata().ok()?.len();
            Some(ProjectFile {
                url: format!("public/{name}"),
                name,
                size_bytes,
            })
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

pub fn read_props_json(studio_dir: &Path) -> String {
    fs::read_to_string(studio_dir.join("props.json")).unwrap_or_else(|_| {
        r##"{"title":"sayakanremotion Studio","subtitle":"Remotion + Multi-AI · Created by justadnan","bgColor":"#141210","accentColor":"#e87b52","durationSec":5,"width":1280,"height":720}"##.to_string()
    })
}

pub fn write_props_json(studio_dir: &Path, body: &str) -> Result<(), String> {
    let trimmed = body.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err("Invalid props JSON object".to_string());
    }
    fs::write(studio_dir.join("props.json"), format!("{trimmed}\n"))
        .map_err(|e| format!("Failed to save props.json: {e}"))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Failed to create dir {}: {e}", dst.display()))?;
    let entries = fs::read_dir(src).map_err(|e| format!("Failed to read {}: {e}", src.display()))?;
    for entry in entries.flatten() {
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else if p.is_file() {
            fs::copy(&p, &target).map_err(|e| format!("Failed to copy {}: {e}", p.display()))?;
        }
    }
    Ok(())
}

pub fn backup_studio_src(studio_dir: &Path, backup_dir: &Path) -> Result<(), String> {
    let src_dir = studio_dir.join("src");
    if !src_dir.is_dir() {
        return Ok(());
    }
    if backup_dir.exists() {
        let _ = fs::remove_dir_all(backup_dir);
    }
    copy_dir_recursive(&src_dir, backup_dir)
}

pub fn restore_studio_src(studio_dir: &Path, backup_dir: &Path) -> Result<(), String> {
    if !backup_dir.is_dir() {
        return Err("Belum ada backup untuk di-undo.".to_string());
    }
    let src_dir = studio_dir.join("src");
    if src_dir.exists() {
        fs::remove_dir_all(&src_dir).map_err(|e| format!("Failed to clear studio/src: {e}"))?;
    }
    copy_dir_recursive(backup_dir, &src_dir)
}

/// Build CLI arguments for `remotion render`.
/// Uses Remotion's isolated headless shell by default to avoid Windows Edge `Closed with 0` conflicts,
/// unless `REMOTION_BROWSER_EXECUTABLE` is explicitly provided.
pub fn build_render_args(
    cli_js: &Path,
    composition_id: &str,
    out_file: &Path,
    custom_browser: Option<&str>,
) -> Vec<String> {
    let mut args = vec![
        cli_js.display().to_string(),
        "render".to_string(),
        "src/index.ts".to_string(),
        composition_id.to_string(),
        out_file.display().to_string(),
    ];
    if let Some(browser) = custom_browser.map(str::trim).filter(|s| !s.is_empty()) {
        args.push(format!("--browser-executable={browser}"));
    }
    args
}

/// Render a Remotion composition to `projects/<output_name>` streaming progress lines.
pub fn render_video(
    env: EnvStatus,
    composition_id: String,
    output_name: String,
    tx: Sender<String>,
) {
    let cli_js = match remotion_cli_js(&env.studio_dir) {
        Ok(p) => p,
        Err(e) => {
            let _ = tx.send(format!("ERROR: {e}"));
            return;
        }
    };

    let out_file = env.projects_dir.join(&output_name);
    let custom_browser = std::env::var("REMOTION_BROWSER_EXECUTABLE").ok();
    let args = build_render_args(
        &cli_js,
        &composition_id,
        &out_file,
        custom_browser.as_deref(),
    );

    let mut cmd = Command::new(&env.node_bin);
    cmd.args(&args);

    cmd.current_dir(&env.studio_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let _ = tx.send(format!(
        "Starting Remotion render: {composition_id} -> {output_name}"
    ));

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(format!("ERROR: Failed to spawn render: {e}"));
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let tx_err = tx.clone();
    let err_handle = thread::spawn(move || {
        if let Some(err) = stderr {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                let _ = tx_err.send(line);
            }
        }
    });

    if let Some(out) = stdout {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                let _ = child.kill();
                return;
            }
        }
    }

    let _ = err_handle.join();
    match child.wait() {
        Ok(s) if s.success() => {
            let _ = tx.send(format!("DONE:/api/projects/{output_name}"));
        }
        Ok(s) => {
            let _ = tx.send(format!("ERROR: Render exited with {s}"));
        }
        Err(e) => {
            let _ = tx.send(format!("ERROR: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_output_filenames() {
        assert_eq!(sanitize_mp4_name(Some("intro")), "intro.mp4");
        assert_eq!(sanitize_mp4_name(Some("../evil.mp4")), "___evil.mp4");
        assert_eq!(sanitize_mp4_name(None), "output.mp4");
    }

    #[test]
    fn rejects_unsafe_project_paths() {
        assert!(is_safe_mp4_filename("demo.mp4"));
        assert!(!is_safe_mp4_filename("../secret.mp4"));
        assert!(!is_safe_mp4_filename("sub/demo.mp4"));
        assert!(!is_safe_mp4_filename("notes.txt"));
    }

    #[test]
    fn sanitizes_and_validates_asset_filenames() {
        assert_eq!(sanitize_asset_filename("logo klien.png"), Some("logo_klien.png".into()));
        assert_eq!(sanitize_asset_filename("bgm.mp3"), Some("bgm.mp3".into()));
        assert_eq!(sanitize_asset_filename("../evil.png"), None);
        assert_eq!(sanitize_asset_filename("script.exe"), None);
    }

    #[test]
    fn reads_and_writes_props_json() {
        let tmp = std::env::temp_dir().join(format!("remot2_props_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        assert!(read_props_json(&tmp).contains("sayakanremotion Studio"));
        write_props_json(&tmp, r#"{"title":"Updated","durationSec":8}"#).unwrap();
        assert!(read_props_json(&tmp).contains("Updated"));
        assert!(write_props_json(&tmp, "not json").is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn backs_up_and_restores_studio_src() {
        let tmp = std::env::temp_dir().join(format!("remot2_undo_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let studio = tmp.join("studio");
        let backup = tmp.join("backup");
        fs::create_dir_all(studio.join("src")).unwrap();
        fs::write(studio.join("src").join("MainVideo.tsx"), "v1").unwrap();

        backup_studio_src(&studio, &backup).unwrap();
        fs::write(studio.join("src").join("MainVideo.tsx"), "v2_broken").unwrap();
        restore_studio_src(&studio, &backup).unwrap();

        assert_eq!(fs::read_to_string(studio.join("src").join("MainVideo.tsx")).unwrap(), "v1");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn builds_render_args_without_forcing_system_edge() {
        let args = build_render_args(
            Path::new("cli.js"),
            "MainVideo",
            Path::new("out.mp4"),
            None,
        );
        assert!(!args.iter().any(|a| a.starts_with("--browser-executable=")));

        let custom = build_render_args(
            Path::new("cli.js"),
            "MainVideo",
            Path::new("out.mp4"),
            Some("C:\\chrome.exe"),
        );
        assert!(custom.contains(&"--browser-executable=C:\\chrome.exe".to_string()));
    }
}
