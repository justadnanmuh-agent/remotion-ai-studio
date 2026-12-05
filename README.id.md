**Bahasa Indonesia** | [English](README.md)

# sayakanremotion — Studio Video Remotion + Multi-AI Portable

> **Created by justadnan**

**sayakanremotion** adalah launcher & studio web portable berbasis Rust (tanpa dependency crate eksternal) yang menyatukan **Remotion** dengan berbagai asisten AI (**Antigravity `agy`**, **Claude Code**, **OpenAI Codex**, dan **OpenCode**) dalam satu tampilan browser yang nyaman untuk video editor dan bisa dibuka dari HP/tablet lewat jaringan Wi-Fi (LAN).

---

## Cuplikan Tampilan Web UI

![sayakanremotion Studio UI](docs/ui-preview.svg)

### Penjelasan Bagian Web UI
- **Bar Atas (Studio Bar):**
  - **Pil Asisten AI (Tengah):** Klik untuk berpindah antara `Google AI (agy)`, `Claude Code`, `ChatGPT Codex`, atau `OpenCode`, memilih **Model**, melihat mode **Worker** (`Auto` vs `Direct`), serta menyalakan/mematikan **Sync CLI** (`settings.json`).
  - **Toggle `ID | EN`:** Mengganti seluruh bahasa UI antara Indonesia dan Inggris secara langsung.
  - **Pil LAN & `New Chat`:** Info alamat LAN untuk akses dari HP, serta tombol memulai sesi baru agar token lebih hemat.
- **Panel Kiri — Monitor & Export Stage:**
  - **Live Preview On-Demand:** Preview Remotion hanya menyala saat tombol `Start Preview` diklik agar laptop tetap enteng.
  - **Rasio Layar (`16:9` | `9:16` | `1:1`):** Ubah ukuran monitor dan resolusi komposisi (YouTube, Reels/TikTok, atau Square) dalam 1 klik.
  - **Export MP4 & Baris `Takes`:** Render video `.mp4` ke folder `projects/` memakai browser sistem (Edge/Chrome), lalu putar atau download langsung dari baris **Takes**.
- **Panel Kanan — 4 Tab Director Rail (`Chat` | `Brief` | `Edit` | `Aset`) + `Undo`:**
  - **`Chat`:** Pilih **Skill** video, kirim arahan dengan bahasa sehari-hari, dan nikmati auto-backup `studio/src/` sebelum setiap edit AI (bisa dibatalkan 1 klik lewat **`Undo`**).
  - **`Brief`:** Isi Topik, Format, Durasi, dan Gaya → klik **`Brainstorm 3 Konsep`** untuk menyepakati storyboard dulu tanpa mengedit file, atau **`Langsung Buat Video`**.
  - **`Edit` (Mini-Inspector `0 Token`):** Ubah judul, subjudul, warna background/aksen, dan durasi langsung ke `studio/props.json` tanpa memanggil AI.
  - **`Aset`:** Upload logo, foto produk, atau audio ke `studio/public/` dan sisipkan ke chat dalam 1 klik.
- **Footer Bawah:** Pemantau **Sisa Kuota 5 Jam & Mingguan** (untuk `agy`), link dukungan kopi Tuku, dan kredit pembuat.

---

## Cara Pakai Cepat

1. Download paket rilis sesuai OS-mu dari halaman **Releases** dan ekstrak.
2. Jalankan aplikasi:
   - **Windows:** Klik dua kali `run.exe` (atau jalankan `.\run.exe` di PowerShell).
   - **Linux / Ubuntu:** `chmod +x run.sh && ./run.sh`
3. Pada run pertama, `sayakanremotion` otomatis mengecek Node.js, dependency Remotion, browser sistem, dan AI CLI yang terpasang (menawarkan install `agy` otomatis jika belum ada), lalu mencetak URL Local & LAN (mis. `http://192.168.1.10:3000/?token=xxxxxxxxxxxx`) beserta token aksesnya.

---

## Opsi CLI

| Flag | Default | Fungsi |
| :--- | :--- | :--- |
| `--port <PORT>` | `3000` | Port webserver (`preview` memakai `<PORT + 1>`) |
| `--login` | `false` | Paksa login ulang `agy acp --login` di terminal |
| `--model <MODEL>` | Dari `settings.json` / `Orchestrator (Neon)` | Model / Orchestrator `agy` |
| `--token <TOKEN>` | Random 12 char | Set token akses LAN secara manual |
| `--check-only` | `false` | Jalankan scanner + cek auth saja tanpa menyalakan server |

---

## Dukungan / Support

Jika **sayakanremotion** membantu pekerjaan videomu, bantu Adnan beli kopi Tuku di sini:  
👉 **[https://saweria.co/dukungkevinbeliskin](https://saweria.co/dukungkevinbeliskin)**

---

*Created by justadnan · Lisensi [MIT](LICENSE)*
