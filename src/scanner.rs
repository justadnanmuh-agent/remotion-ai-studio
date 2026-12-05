//! Smart pre-flight environment scanner for portable execution.
//! Created by justadnan.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Default)]
pub struct DetectedEngines {
    pub agy: Option<PathBuf>,
    pub claude: Option<PathBuf>,
    pub codex: Option<PathBuf>,
    pub opencode: Option<PathBuf>,
}

impl DetectedEngines {
    pub fn primary(&self) -> Option<(&'static str, &PathBuf)> {
        if let Some(p) = &self.agy {
            return Some(("agy", p));
        }
        if let Some(p) = &self.claude {
            return Some(("claude", p));
        }
        if let Some(p) = &self.codex {
            return Some(("codex", p));
        }
        if let Some(p) = &self.opencode {
            return Some(("opencode", p));
        }
        None
    }

    pub fn by_name(&self, name: &str) -> Option<&PathBuf> {
        match name {
            "agy" => self.agy.as_ref(),
            "claude" => self.claude.as_ref(),
            "codex" => self.codex.as_ref(),
            "opencode" => self.opencode.as_ref(),
            _ => None,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            r#"{{"agy":{},"claude":{},"codex":{},"opencode":{}}}"#,
            self.agy.is_some(),
            self.claude.is_some(),
            self.codex.is_some(),
            self.opencode.is_some()
        )
    }
}

#[derive(Debug, Clone)]
pub struct EnvStatus {
    pub node_bin: PathBuf,
    pub browser_bin: Option<PathBuf>,
    pub agy_bin: PathBuf,
    pub active_engine: String,
    pub engines: DetectedEngines,
    pub studio_dir: PathBuf,
    pub projects_dir: PathBuf,
    pub backup_dir: PathBuf,
    pub deps_installed: bool,
    pub agy_logged_in: bool,
}

/// Run the full pre-flight scan, installing only what is missing unless `check_only` is true.
pub fn scan_environment(
    base_dir: &Path,
    force_login: bool,
    check_only: bool,
) -> Result<EnvStatus, String> {
    let studio_dir = base_dir.join("studio");
    let projects_dir = base_dir.join("projects");
    let data_dir = base_dir.join("data");
    let backup_dir = data_dir.join("last-backup");
    let skills_dir = base_dir.join("skills");
    let public_dir = studio_dir.join("public");

    if !check_only {
        fs::create_dir_all(&projects_dir)
            .map_err(|e| format!("Failed to create projects dir: {e}"))?;
        fs::create_dir_all(&data_dir)
            .map_err(|e| format!("Failed to create data dir: {e}"))?;
        fs::create_dir_all(&skills_dir)
            .map_err(|e| format!("Failed to create skills dir: {e}"))?;
        fs::create_dir_all(&public_dir)
            .map_err(|e| format!("Failed to create studio/public dir: {e}"))?;
    }

    let (node_bin, npm_bin) = find_or_install_node(base_dir, check_only)?;
    println!("[OK] Node.js: {}", node_bin.display());

    let deps_installed = if studio_dir.join("package.json").exists() {
        ensure_studio_deps(&studio_dir, &node_bin, &npm_bin, check_only)?
    } else {
        println!("[WARN] studio/package.json not found, skipping Remotion deps check");
        false
    };

    let browser_bin = detect_browser();
    match &browser_bin {
        Some(p) => println!("[OK] System browser: {}", p.display()),
        None => println!("[WARN] No system Chrome/Edge found (Remotion may download headless browser on render)"),
    }

    let mut engines = detect_all_engines(base_dir);
    if engines.primary().is_none() {
        if check_only {
            return Err("Belum ada AI CLI (agy, claude, codex, opencode) yang terpasang.".to_string());
        }
        install_first_ai_cli(base_dir, &mut engines)?;
    }

    let (active_engine, agy_bin) = engines
        .primary()
        .map(|(n, p)| (n.to_string(), p.clone()))
        .ok_or_else(|| "Tidak ada AI CLI yang terdeteksi.".to_string())?;

    println!("[OK] Active AI Engine: {} ({})", active_engine, agy_bin.display());

    let mut agy_logged_in = false;
    if active_engine == "agy" {
        agy_logged_in = check_agy_auth(&agy_bin);
        if force_login || (!agy_logged_in && !check_only) {
            if force_login {
                println!("[INFO] Running interactive agy login (--login requested)...");
            } else {
                println!("[INFO] agy session not authenticated. Starting terminal login...");
            }
            run_agy_login(&agy_bin)?;
            agy_logged_in = check_agy_auth(&agy_bin);
            if !agy_logged_in {
                return Err("agy login did not complete authentication.".to_string());
            }
        }
        if agy_logged_in {
            println!("[OK] agy authentication: active");
        } else {
            println!("[WARN] agy authentication: not logged in");
        }
    }

    Ok(EnvStatus {
        node_bin,
        browser_bin,
        agy_bin,
        active_engine,
        engines,
        studio_dir,
        projects_dir,
        backup_dir,
        deps_installed,
        agy_logged_in,
    })
}

/// Parse major version from `node -v` output (e.g., "v24.19.0" -> Some(24)).
pub fn parse_node_major(version_output: &str) -> Option<u32> {
    let trimmed = version_output.trim().trim_start_matches('v');
    trimmed.split('.').next()?.parse::<u32>().ok()
}

fn find_or_install_node(base_dir: &Path, check_only: bool) -> Result<(PathBuf, PathBuf), String> {
    let portable_dir = base_dir.join("runtime").join("node");
    let (portable_node, portable_npm) = if cfg!(target_os = "windows") {
        (portable_dir.join("node.exe"), portable_dir.join("npm.cmd"))
    } else {
        (portable_dir.join("bin").join("node"), portable_dir.join("bin").join("npm"))
    };

    if portable_node.exists() && portable_npm.exists() {
        return Ok((portable_node, portable_npm));
    }

    if let Ok(out) = Command::new("node").arg("-v").output() {
        if out.status.success() {
            let ver = String::from_utf8_lossy(&out.stdout);
            if parse_node_major(&ver).unwrap_or(0) >= 18 {
                let node_path = resolve_on_path("node").unwrap_or_else(|| PathBuf::from("node"));
                let npm_cmd = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };
                let npm_path = resolve_on_path(npm_cmd).unwrap_or_else(|| PathBuf::from(npm_cmd));
                return Ok((node_path, npm_path));
            }
        }
    }

    if check_only {
        return Err("Node.js (>=18) not found in ./runtime/node or PATH".to_string());
    }

    install_portable_node(&portable_dir)?;
    if portable_node.exists() && portable_npm.exists() {
        Ok((portable_node, portable_npm))
    } else {
        Err("Node.js portable installation completed but binary was not found".to_string())
    }
}

fn install_portable_node(target_dir: &Path) -> Result<(), String> {
    const NODE_VERSION: &str = "v22.14.0";
    fs::create_dir_all(target_dir).map_err(|e| format!("Failed to create runtime/node: {e}"))?;

    let (arch_tag, ext) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("win-x64", "zip"),
        ("windows", "aarch64") => ("win-arm64", "zip"),
        ("linux", "x86_64") => ("linux-x64", "tar.xz"),
        ("linux", "aarch64") => ("linux-arm64", "tar.xz"),
        (os, arch) => return Err(format!("Unsupported platform for auto Node download: {os}/{arch}")),
    };

    let folder_name = format!("node-{NODE_VERSION}-{arch_tag}");
    let archive_name = format!("{folder_name}.{ext}");
    let url = format!("https://nodejs.org/dist/{NODE_VERSION}/{archive_name}");
    let archive_path = target_dir.join(&archive_name);

    println!("[INFO] Node.js >=18 not found. Downloading portable {NODE_VERSION} ({arch_tag})...");
    let dl = Command::new("curl")
        .args(["-fsSL", &url, "-o"])
        .arg(&archive_path)
        .status()
        .map_err(|e| format!("Failed to run curl for Node download: {e}"))?;
    if !dl.success() {
        return Err(format!("Failed to download Node.js from {url}"));
    }

    let extract = Command::new("tar")
        .args(["-xf"])
        .arg(&archive_path)
        .args(["-C"])
        .arg(target_dir)
        .args(["--strip-components=1"])
        .status()
        .map_err(|e| format!("Failed to extract Node archive: {e}"))?;
    let _ = fs::remove_file(&archive_path);
    if !extract.success() {
        return Err("Failed to extract portable Node.js archive".to_string());
    }

    Ok(())
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Compute OS/arch + FNV-1a(package.json) stamp so switching OS triggers clean native reinstall.
pub fn compute_deps_stamp(package_json_bytes: &[u8]) -> String {
    format!(
        "{}-{}:{:016x}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        fnv1a_64(package_json_bytes)
    )
}

/// Check whether `node_modules` exists and `.deps-stamp` matches `expected_stamp`.
pub fn is_deps_cached(studio_dir: &Path, expected_stamp: &str) -> bool {
    if !studio_dir.join("node_modules").is_dir() {
        return false;
    }
    match fs::read_to_string(studio_dir.join(".deps-stamp")) {
        Ok(current) => current.trim() == expected_stamp,
        Err(_) => false,
    }
}

fn ensure_studio_deps(
    studio_dir: &Path,
    node_bin: &Path,
    npm_bin: &Path,
    check_only: bool,
) -> Result<bool, String> {
    let pkg_bytes = fs::read(studio_dir.join("package.json"))
        .map_err(|e| format!("Failed to read studio/package.json: {e}"))?;
    let expected_stamp = compute_deps_stamp(&pkg_bytes);

    if is_deps_cached(studio_dir, &expected_stamp) {
        println!("[OK] Remotion dependencies cached (skipping install)");
        return Ok(true);
    }

    if check_only {
        println!("[INFO] Remotion dependencies not installed yet (run without --check-only to install)");
        return Ok(false);
    }

    println!("[INFO] Installing Remotion dependencies in studio/ ...");
    let mut cmd = Command::new(npm_bin);
    cmd.arg("install").current_dir(studio_dir);
    if let Some(node_dir) = node_bin.parent().filter(|p| !p.as_os_str().is_empty()) {
        let mut paths = vec![node_dir.to_path_buf()];
        if let Some(existing) = std::env::var_os("PATH") {
            paths.extend(std::env::split_paths(&existing));
        }
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PATH", joined);
        }
    }
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to run npm install: {e}"))?;
    if !status.success() {
        return Err("npm install in studio/ failed".to_string());
    }

    fs::write(studio_dir.join(".deps-stamp"), format!("{expected_stamp}\n"))
        .map_err(|e| format!("Failed to write .deps-stamp: {e}"))?;
    println!("[OK] Remotion dependencies installed and stamped");
    Ok(true)
}

pub fn detect_browser() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        let mut candidates = vec![
            PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
            PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
            PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
        ];
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            candidates.push(Path::new(&local_app).join(r"Google\Chrome\Application\chrome.exe"));
            candidates.push(Path::new(&local_app).join(r"Microsoft\Edge\Application\msedge.exe"));
        }
        candidates.into_iter().find(|p| p.is_file())
    } else {
        for bin in ["google-chrome", "chromium", "chromium-browser", "microsoft-edge"] {
            if let Some(p) = resolve_on_path(bin) {
                return Some(p);
            }
        }
        None
    }
}

pub fn default_agy_install_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if cfg!(target_os = "windows") {
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            paths.push(Path::new(&local_app).join(r"agy\bin\agy.exe"));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        paths.push(Path::new(&home).join(".local/bin/agy"));
        paths.push(PathBuf::from("/usr/local/bin/agy"));
    }
    paths
}

#[allow(dead_code)]
pub fn is_yes_response(input: &str) -> bool {
    let t = input.trim().to_ascii_lowercase();
    t.is_empty() || t == "y" || t == "yes"
}

fn locate_agy_binary(base_dir: &Path) -> Option<PathBuf> {
    let local_bin = if cfg!(target_os = "windows") {
        base_dir.join("runtime").join("agy").join("agy.exe")
    } else {
        base_dir.join("runtime").join("agy").join("agy")
    };
    if local_bin.is_file() {
        return Some(local_bin);
    }

    let name = if cfg!(target_os = "windows") { "agy.exe" } else { "agy" };
    if let Some(p) = resolve_on_path(name) {
        return Some(p);
    }

    for candidate in default_agy_install_paths() {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if Command::new("agy")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("agy"));
    }

    None
}

fn locate_cli_binary(name: &str) -> Option<PathBuf> {
    let bin = if cfg!(target_os = "windows") {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    if let Some(p) = resolve_on_path(&bin) {
        return Some(p);
    }
    if cfg!(target_os = "windows") {
        let cmd_name = format!("{name}.cmd");
        if let Some(p) = resolve_on_path(&cmd_name) {
            return Some(p);
        }
    }
    None
}

fn detect_all_engines(base_dir: &Path) -> DetectedEngines {
    DetectedEngines {
        agy: locate_agy_binary(base_dir),
        claude: locate_cli_binary("claude"),
        codex: locate_cli_binary("codex"),
        opencode: locate_cli_binary("opencode"),
    }
}

fn install_first_ai_cli(base_dir: &Path, engines: &mut DetectedEngines) -> Result<(), String> {
    println!("\n[INFO] Belum ada Asisten AI terpasang. Kamu punya akun AI berlangganan apa?");
    println!("  [1] Google AI Pro (agy)  — Rekomendasi (install otomatis)");
    println!("  [2] Claude Pro/Max       — Pakai Claude Code");
    println!("  [3] ChatGPT Plus/Pro     — Pakai OpenAI Codex");
    println!("  [4] OpenCode             — Multi-provider / Lokal");
    print!("Pilih nomor [1]: ");
    let _ = io::stdout().flush();
    let mut choice = String::new();
    let _ = io::stdin().read_line(&mut choice);

    match choice.trim() {
        "" | "1" => {
            let bin = install_official_agy(base_dir)?;
            engines.agy = Some(bin);
            Ok(())
        }
        "2" => Err("Install Claude Code lalu jalankan ulang: npm i -g @anthropic-ai/claude-code && claude".to_string()),
        "3" => Err("Install OpenAI Codex lalu jalankan ulang: npm i -g @openai/codex && codex".to_string()),
        "4" => Err("Install OpenCode lalu jalankan ulang: npm i -g opencode-ai && opencode".to_string()),
        _ => Err("Pilihan tidak valid. Jalankan ulang dan pilih 1-4.".to_string()),
    }
}

fn install_official_agy(base_dir: &Path) -> Result<PathBuf, String> {
    let status = if cfg!(target_os = "windows") {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "irm https://antigravity.google/cli/install.ps1 | iex",
            ])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    } else {
        Command::new("sh")
            .args(["-c", "curl -fsSL https://antigravity.google/cli/install.sh | sh"])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    }
    .map_err(|e| format!("Gagal menjalankan installer agy: {e}"))?;

    if !status.success() {
        return Err("Installer agy gagal. Coba install manual dari https://antigravity.google".to_string());
    }

    locate_agy_binary(base_dir).ok_or_else(|| {
        "agy sudah terinstall tetapi belum terdeteksi; tutup lalu buka ulang terminal.".to_string()
    })
}

pub fn check_agy_auth(agy_bin: &Path) -> bool {
    Command::new(agy_bin)
        .arg("usage")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn run_agy_login(agy_bin: &Path) -> Result<(), String> {
    let status = Command::new(agy_bin)
        .args(["acp", "--login"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to launch agy acp --login: {e}"))?;

    if !status.success() {
        return Err(format!("agy login exited with status {status}"));
    }
    Ok(())
}

fn resolve_on_path(binary: &str) -> Option<PathBuf> {
    let finder = if cfg!(target_os = "windows") { "where" } else { "which" };
    let out = Command::new(finder).arg(binary).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(PathBuf::from(first))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_node_major_versions() {
        assert_eq!(parse_node_major("v24.19.0\n"), Some(24));
        assert_eq!(parse_node_major("18.20.1"), Some(18));
        assert_eq!(parse_node_major("invalid"), None);
    }

    #[test]
    fn deps_stamp_changes_when_package_json_changes() {
        let s1 = compute_deps_stamp(br#"{"name":"studio","version":"1.0.0"}"#);
        let s2 = compute_deps_stamp(br#"{"name":"studio","version":"1.0.1"}"#);
        assert_ne!(s1, s2);
        assert!(s1.starts_with(&format!("{}-{}:", std::env::consts::OS, std::env::consts::ARCH)));
    }

    #[test]
    fn deps_cache_matches_and_invalidates_correctly() {
        let tmp = std::env::temp_dir().join(format!("remot2_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("node_modules")).unwrap();

        let stamp = compute_deps_stamp(b"{}");
        assert!(!is_deps_cached(&tmp, &stamp));

        fs::write(tmp.join(".deps-stamp"), format!("{stamp}\n")).unwrap();
        assert!(is_deps_cached(&tmp, &stamp));
        assert!(!is_deps_cached(&tmp, "other-os:0000"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn recognizes_yes_responses_and_default_agy_paths() {
        assert!(is_yes_response(""));
        assert!(is_yes_response("y\n"));
        assert!(is_yes_response("YES"));
        assert!(!is_yes_response("n"));
        assert!(!default_agy_install_paths().is_empty());
    }
}
