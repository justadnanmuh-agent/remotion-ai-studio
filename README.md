[Bahasa Indonesia](README.id.md) | **English**

# sayakanremotion — Portable Remotion + Multi-AI Video Studio

> **Created by justadnan**

**sayakanremotion** is a zero-dependency portable Rust launcher and web studio that combines **Remotion** with multiple AI coding agents (**Antigravity `agy`**, **Claude Code**, **OpenAI Codex**, and **OpenCode**) in a clean browser interface accessible from your laptop or phone over LAN.

---

## Web UI Preview

![sayakanremotion Studio UI](docs/ui-preview.svg)

### Inside the Web UI
- **Top Studio Bar:** Displays the `sayakanremotion` brand, a unified **AI Engine Pill** (click to switch between `Google AI`, `Claude`, `Codex`, `OpenCode`, pick a model, inspect Worker mode, or toggle 2-way `Sync CLI` to `settings.json`), an **`ID | EN`** language switcher, LAN IP status, and `New Chat`.
- **Left — Monitor & Export Stage:**
  - **On-Demand Live Preview:** Keeps your laptop light by only starting Remotion Studio when you click `Start Preview`.
  - **Aspect Ratio Switcher (`16:9` | `9:16` | `1:1`):** Instantly adapts the monitor and composition dimensions for YouTube, Reels/TikTok, or Square videos.
  - **Export MP4 & Takes Strip:** Renders `.mp4` videos into `projects/` using your system browser (Edge/Chrome) and lets you play or download every rendered take directly.
- **Right — 4-Tab Director Rail (`Chat` | `Brief` | `Edit` | `Assets`) + `Undo`:**
  - **`Chat`:** Pick a video **Skill**, describe edits in plain language, and get automatic `studio/src/` backups before every AI edit (paired with 1-click **`Undo`**).
  - **`Brief`:** Fill in topic, format, duration, and mood — click **Brainstorm 3 Concepts** to align on a storyboard without spending code-edit tokens, or **Build Video Now**.
  - **`Edit` (0-Token Mini-Inspector):** Tweak title, subtitle, background/accent colors, and duration directly in `studio/props.json` with **zero AI tokens**.
  - **`Assets`:** Upload logos, product photos, or audio into `studio/public/` and insert them into chat in one click.
- **Bottom Footer:** Live **5-Hour & Weekly Quota** monitor (for `agy`), a centered coffee support link, and attribution.

---

## Quick Start

1. Download the release archive for your OS from the **Releases** page and extract it.
2. Run the launcher:
   - **Windows:** Double-click `run.exe` (or run `.\run.exe` in PowerShell).
   - **Linux / Ubuntu:** `chmod +x run.sh && ./run.sh`
3. On first run, `sayakanremotion` scans for Node.js, Remotion dependencies, your system browser, and installed AI CLIs (offering to install `agy` automatically if none are found), then prints your local & LAN URL with a one-time access token.

---

## CLI Flags

| Flag | Default | Description |
| :--- | :--- | :--- |
| `--port <PORT>` | `3000` | Webserver port (`preview` uses `<PORT + 1>`) |
| `--login` | `false` | Force interactive `agy acp --login` in terminal |
| `--model <MODEL>` | From `settings.json` / `Orchestrator (Neon)` | Active `agy` model/orchestrator |
| `--token <TOKEN>` | Random 12-char | Custom LAN access token |
| `--check-only` | `false` | Run environment & auth scanner and exit |

---

## Support

If **sayakanremotion** helps your video workflow, you can buy Adnan a Tuku coffee here:  
👉 **[https://saweria.co/dukungkevinbeliskin](https://saweria.co/dukungkevinbeliskin)**

---

*Created by justadnan · Licensed under [MIT](LICENSE)*
