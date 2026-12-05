//! remot2 — Portable Remotion + Antigravity CLI Orchestrator Studio
//! Created by justadnan.

mod agy;
mod json;
mod remotion;
mod scanner;
mod server;
mod skills;

use crate::agy::AgyConfig;
use crate::remotion::PreviewManager;
use crate::server::AppState;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::net::{TcpListener, UdpSocket};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, RwLock};

struct CliArgs {
    port: u16,
    force_login: bool,
    model: String,
    model_explicit: bool,
    effort: String,
    check_only: bool,
    no_open: bool,
    token: Option<String>,
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        port: 3000,
        force_login: false,
        model: "Orchestrator (Neon)".to_string(),
        model_explicit: false,
        effort: String::new(),
        check_only: false,
        no_open: false,
        token: None,
    };

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--login" => args.force_login = true,
            "--check-only" => args.check_only = true,
            "--no-open" => args.no_open = true,
            "--port" => {
                if let Some(v) = it.next().and_then(|s| s.parse::<u16>().ok()) {
                    args.port = v;
                }
            }
            "--model" => {
                if let Some(v) = it.next() {
                    args.model = v;
                    args.model_explicit = true;
                }
            }
            "--effort" => {
                if let Some(v) = it.next() {
                    args.effort = v;
                }
            }
            "--token" => {
                if let Some(v) = it.next() {
                    args.token = Some(v);
                }
            }
            "--help" | "-h" => {
                println!(
                    "sayakanremotion — Portable Remotion + Multi-AI Studio (Created by justadnan)\n\
                     Usage: remot2 [OPTIONS]\n\
                     Options:\n\
                       --port <PORT>       Webserver port (default: 3000)\n\
                       --login             Force interactive agy terminal login\n\
                       --model <MODEL>     agy model/orchestrator (default: \"Orchestrator (Neon)\")\n\
                       --effort <LEVEL>    Reasoning effort if supported by model\n\
                       --token <TOKEN>     Custom LAN access token (default: random 12-char)\n\
                       --no-open           Do not auto-open browser on startup\n\
                       --check-only        Scan environment and auth status, then exit"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

fn resolve_base_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("studio").is_dir() {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1).take(4) {
            if ancestor.join("studio").is_dir() {
                return ancestor.to_path_buf();
            }
        }
    }
    cwd
}

fn detect_lan_ip() -> String {
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
        return "127.0.0.1".to_string();
    };
    if sock.connect("8.8.8.8:80").is_err() {
        return "127.0.0.1".to_string();
    }
    sock.local_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

fn generate_token() -> String {
    const CHARSET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut out = String::with_capacity(12);
    for i in 0..12 {
        let mut h = RandomState::new().build_hasher();
        h.write_usize(i);
        let idx = (h.finish() as usize) % CHARSET.len();
        out.push(CHARSET[idx] as char);
    }
    out
}

fn open_browser(url: &str) {
    if cfg!(target_os = "windows") {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    } else {
        let _ = Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn pause_before_exit(check_only: bool) {
    if check_only {
        return;
    }
    print!("\nTekan Enter untuk menutup...");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    let _ = io::stdin().read_line(&mut buf);
}

fn main() {
    let mut cli = parse_args();
    println!("=========================================================");
    println!("  sayakanremotion — Portable Remotion + Multi-AI Studio");
    println!("  Created by justadnan");
    println!("=========================================================");

    if !cli.model_explicit {
        if let Some(saved) = agy::agy_settings_path().and_then(|p| agy::read_cli_model(&p)) {
            cli.model = saved;
        }
    }

    let base_dir = resolve_base_dir();
    let env = match scanner::scan_environment(&base_dir, cli.force_login, cli.check_only) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("[ERROR] {err}");
            pause_before_exit(cli.check_only);
            std::process::exit(1);
        }
    };

    let lan_ip = detect_lan_ip();
    let skills_dir = base_dir.join("skills");
    let found_skills = skills::list_skills(&skills_dir);
    if cli.effort.is_empty() {
        println!("[OK] Model: {}", cli.model);
    } else {
        println!("[OK] Model: {} (effort: {})", cli.model, cli.effort);
    }
    println!("[OK] Skills found: {} in {}", found_skills.len(), skills_dir.display());
    if cli.check_only {
        println!("[OK] Check-only complete. LAN IP detected: {lan_ip}");
        return;
    }

    let token = cli.token.unwrap_or_else(generate_token);
    let preview_port = cli.port.saturating_add(1);
    let preview = Arc::new(PreviewManager::new(preview_port));

    let state = AppState {
        agy_cfg: Arc::new(RwLock::new(AgyConfig {
            engine: env.active_engine.clone(),
            agy_bin: env.agy_bin.clone(),
            model: cli.model,
            effort: cli.effort,
            mode: String::new(),
            studio_dir: env.studio_dir.clone(),
        })),
        env,
        base_dir,
        skills_dir,
        sync_cli: Arc::new(RwLock::new(true)),
        token: token.clone(),
        lan_ip: lan_ip.clone(),
        port: cli.port,
        preview,
    };

    let bind_addr = format!("0.0.0.0:{}", cli.port);
    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[ERROR] Cannot bind {bind_addr}: {e}");
            pause_before_exit(cli.check_only);
            std::process::exit(1);
        }
    };

    let local_url = format!("http://127.0.0.1:{}/?token={}", cli.port, token);
    println!();
    println!("Web UI ready! Open in browser:");
    println!("  Local : {}", local_url);
    println!("  LAN   : http://{}:{}/?token={}", lan_ip, cli.port, token);
    println!("  Token : {}", token);
    println!();
    println!("Press Ctrl+C to stop.");

    if !cli.no_open {
        open_browser(&local_url);
    }

    server::serve(listener, state);
}
