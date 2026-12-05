# Panduan Portable & Cross-Platform (Windows + Ubuntu)

> **Created by justadnan**

## Struktur Folder Portable

```text
remot2/
├── run.exe                   # Binary Rust untuk Windows
├── run.sh                    # Wrapper launcher untuk Linux/Ubuntu
├── bin/
│   └── remot2-linux-x64      # Binary Rust untuk Linux/Ubuntu
├── studio/                   # Template Remotion (React + TypeScript)
├── runtime/                  # Terisi otomatis HANYA jika Node/agy lokal belum ada
├── projects/                 # Output video (.mp4)
└── data/                     # Data lokal runtime
```

## Mekanisme Smart Stamp (`.deps-stamp`)

File `studio/.deps-stamp` menyimpan format:
```text
<os>-<arch>:<sha256(studio/package.json)>
```
- Jika folder `remot2/` dijalankan di laptop Windows yang sama berulang kali → stamp cocok → **skip `npm install`**.
- Jika folder `remot2/` disalin ke Ubuntu/Linux → OS berubah (`windows` → `linux`) → stamp tidak cocok → otomatis menjalankan `npm install` sekali agar `@remotion/compositor-linux-x64` terpasang dengan benar.

## Cara Build Binary Linux (`bin/remot2-linux-x64`)

Dari WSL Ubuntu atau mesin Linux/Ubuntu:
```bash
cargo build --release
mkdir -p bin
cp target/release/remot2 bin/remot2-linux-x64
chmod +x run.sh bin/remot2-linux-x64
```

## Catatan Keamanan Portable

- **Jangan** menyalin folder kredensial Google (`~/.gemini/antigravity-cli/`) ke dalam folder portable jika folder tersebut akan dibagikan ke orang lain. Biarkan setiap mesin login menggunakan `agy acp --login` masing-masing.

---

*Created by justadnan*
