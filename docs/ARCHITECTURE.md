# Arsitektur remot2

> **Created by justadnan**

## Alur Startup & Eksekusi

```mermaid
flowchart TD
    A["Start run.exe / ./run.sh"] --> B["Smart Scanner"]
    B --> B1["Cek ./runtime/node atau node >= 18 di PATH"]
    B1 --> B2["Cek studio/node_modules + .deps-stamp"]
    B2 --> B3["Deteksi Browser Sistem (Edge / Chrome)"]
    B3 --> C["Cek Auth agy (agy usage)"]
    C -->|Belum login / --login| D["agy acp --login di Terminal"]
    D --> E["Start Rust std HTTP/SSE Webserver (0.0.0.0:3000)"]
    C -->|Sudah login| E
    E --> F["Web UI Embedded (Split Screen + Model & Skill Selector)"]
    F -->|POST /api/config| F2["Update Model/Orchestrator & Effort Live"]
    F -->|Chat SSE + --add-dir skills| G["agy -p --model Orchestrator --output-format stream-json"]
    F -->|Toggle Preview| H["remotion studio --port 3001 --no-open"]
    F -->|Render MP4| I["remotion render --browser-executable=... -> projects/*.mp4"]
```

## Mengapa Tetap Ringan?

1. **Web UI di-embed ke binary Rust:** Tidak perlu server frontend terpisah (`include_str!("../web/index.html")`).
2. **Preview On-Demand:** `remotion studio` tidak dijalankan saat idle; hanya menyala saat tombol **Start Preview** ditekan, dan dimatikan saat **Stop Preview** atau Ctrl+C.
3. **Pakai Browser Sistem:** Render MP4 memanfaatkan Edge/Chrome yang sudah terpasang di OS target lewat flag `--browser-executable`, sehingga tidak perlu menyimpan Chromium 150 MB di folder portable.
4. **Rust Compositor Bawaan Remotion:** Encoding & muxing video tetap berjalan native lewat `@remotion/compositor-*`.

---

*Created by justadnan*
