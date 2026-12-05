# Panduan Lengkap Beta Tester — sayakanremotion

> **Created by justadnan** · Versi Beta

Selamat datang di **sayakanremotion**! Aplikasi ini dibuat khusus supaya kamu bisa bikin animasi/video **Remotion** cukup lewat obrolan bahasa Indonesia (atau Inggris), tanpa perlu paham coding sama sekali.

---

## 1. Persiapan & Cara Buka

1. **Ekstrak `sayakanremotion-beta.zip`** ke folder biasa (misalnya `D:\sayakanremotion`), jangan di dalam `C:\Program Files`.
2. **Klik dua kali `run.exe`**.
   - **Kalau belum ada Asisten AI di laptopmu:** Layar hitam akan menawarkan pilihan akun AI (`[1] Google AI Pro (agy)` tekan **Enter** untuk install otomatis, atau pilih Claude/Codex/OpenCode).
   - **Run pertama kali:** Mengunduh komponen Remotion ke `studio/` (±1–2 menit). Run berikutnya langsung ngebut.
   - **Login Google (cukup sekali):** Buka link OAuth yang muncul, pilih akun Google AI Pro-mu, lalu tempel kodenya kembali ke terminal.
3. **Buka link `Local` di Chrome/Edge** (atau link `LAN` dari HP/iPad di Wi-Fi yang sama).

---

## 2. Mengenal Tampilan UI (Bagian per Bagian)

### A. Baris Atas (Studio Bar)
- **`sayakanremotion BETA`**: Nama aplikasi.
- **Pil Tengah (`Google AI · Orchestrator (Neon) ▾`)**: Klik untuk memilih **Asisten AI** (`Google AI`, `Claude`, `ChatGPT Codex`, `OpenCode`), **Model**, melihat **Mode Worker** (`Auto` vs `Direct`), dan tombol **Sync CLI**.
- **Tombol `ID | EN`**: Ganti bahasa tampilan antara Indonesia dan Inggris secara langsung.
- **Pil LAN & `New Chat`**: Alamat untuk buka dari HP, dan tombol mulai obrolan baru agar token hemat.

### B. Layar Kiri (Monitor & Export)
- **`Start Preview` / `Stop Preview`** & **`Reload`**: Lihat animasi Remotion langsung di browser (matikan saat sedang chat agar laptop tetap enteng).
- **Tombol Rasio (`16:9` | `9:16` | `1:1`)**: Ubah bentuk layar untuk YouTube, Reels/TikTok, atau Square.
- **Baris `Export MP4`**: Ketik nama file output lalu klik **`Export MP4`** — hasil `.mp4` tersimpan di folder `projects/`.
- **Baris `Takes`**: Daftar video `.mp4` yang sudah jadi. Klik namanya untuk putar di monitor, atau klik ikon panah untuk download.

### C. Layar Kanan (4 Tab: `Chat` | `Brief` | `Edit` | `Aset`) + `Undo`
- **Tombol `Undo` (pojok kanan atas panel):** Jika hasil edit AI dirasa kurang pas atau error, klik **Undo** untuk mengembalikan kode video ke kondisi sebelum edit terakhir.
- **Tab `Chat`:** Pilih **Skill** (gaya video), ketik arahanmu, dan kirim. Jika obrolan sudah panjang, akan muncul pengingat **New Chat** agar kuota hemat.
- **Tab `Brief`:** Isi Topik, Format, Durasi, dan Gaya → klik **`Brainstorm 3 Konsep`** (dapat 3 ide storyboard tanpa mengedit video dulu) atau **`Langsung Buat Video`**.
- **Tab `Edit` (`0 Token · Instan`):** Ubah **Judul Utama**, **Subjudul**, **Background**, **Warna Aksen**, dan **Durasi** langsung tanpa memanggil AI (hemat kuota 100%).
- **Tab `Aset`:** Upload logo (`.png`), foto produk (`.jpg`), atau musik (`.mp3`/`.wav`) ke `studio/public/`, lalu klik **`Pakai di Chat`**.

### D. Baris Bawah (Footer)
- **Kiri (`Gemini · 5h: ... · Weekly: ...`)**: Sisa kuota 5 jam & mingguan (klik untuk detail & tombol Refresh).
- **Tengah:** Link dukungan kopi Tuku via Saweria (`https://saweria.co/dukungkevinbeliskin`).

---

## 3. Mengenal 6 Pilihan Skill (Dengan Perumpamaan)

1. **Default (Remotion):** *Seperti template Motion Graphics serbaguna.* Paling cepat untuk intro, lower-third, dan teks animasi.
2. **OneTake:** *Seperti video peluncuran produk gaya Apple.* Kamera bergerak mulus terus-menerus tanpa hard cut.
3. **Lemo-Opuscar:** *Seperti studio gaya film artistik.* Puluhan gaya (cat minyak, cat air, infografis retro) murni dari animasi.
4. **Collage B-roll:** *Seperti B-roll potongan majalah dokumenter YouTube (Vox).* *(Butuh API key image generation tambahan).*
5. **Claude Animation Base:** *Seperti kartun gambar tangan klasik* dengan tekstur kertas & cat air (`p5.js`).
6. **HyperFrames:** *Mesin video alternatif berbasis halaman web* (HTML/CSS/JS).

---

*Created by justadnan*
