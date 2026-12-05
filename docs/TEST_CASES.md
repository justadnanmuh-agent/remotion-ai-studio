# Test Cases & Verification Matrix — sayakanlawan

> **Created by justadnan**

## 1. Automated Unit Tests (`cargo test`)

| ID | Modul | Fungsi Test | Yang Diverifikasi |
| :--- | :--- | :--- | :--- |
| TC-01 | `json.rs` | `escapes_and_extracts_json_strings` | Escape karakter khusus JSON (`"`, `\`, `\n`) dan ekstraksi field string |
| TC-02 | `scanner.rs` | `parses_node_major_versions` | Parsing output `node -v` (`v24.19.0` -> `24`, invalid -> `None`) |
| TC-03 | `scanner.rs` | `deps_stamp_changes_when_package_json_changes` | Hash `.deps-stamp` berubah saat `package.json` berubah & menyertakan `<os>-<arch>` |
| TC-04 | `scanner.rs` | `deps_cache_matches_and_invalidates_correctly` | Cache `node_modules` dilewati jika stamp cocok dan di-invalidate jika OS/hash beda |
| TC-05 | `scanner.rs` | `recognizes_yes_responses_and_default_agy_paths` | Input konfirmasi install otomatis `agy` (`""`, `"y"`, `"YES"`, `"n"`) & path default OS |
| TC-06 | `agy.rs` | `parses_session_and_assistant_text` | Parsing `conversation_id` dan teks assistant |
| TC-07 | `agy.rs` | `parses_tool_call_and_error` | Parsing event tool call dan error |
| TC-08 | `agy.rs` | `falls_back_gracefully_for_plain_text` | Fallback aman saat stdout `agy` mengirim baris non-JSON |
| TC-09 | `agy.rs` | `parses_agy_models_with_orchestrator_first` | Parsing output `agy models`, mengabaikan header, dan mengurutkan `Orchestrator` paling atas |
| TC-10 | `agy.rs` | `parses_real_agy_1_5_24_stream_json_events` | Parsing schema riil `agy 1.5.24` (`init`, `step_update` + `text_delta`, `result` ERROR) |
| TC-11 | `agy.rs` | `reads_and_writes_cli_model_preserving_other_keys` | Sinkronisasi 2-arah `settings.json` (buat baru, update `"model"`, sisipkan `"model"`) tanpa merusak key lain |
| TC-12 | `skills.rs` | `discovers_frontmatter_nested_and_readme_skills` | Auto-discovery `SKILL.md` langsung, nested, `README.md`, dan blokir path traversal (`../`) |
| TC-13 | `remotion.rs` | `sanitizes_output_filenames` | Sanitasi nama output MP4 dari karakter berbahaya |
| TC-14 | `remotion.rs` | `rejects_unsafe_project_paths` | Blokir path traversal dan non-`.mp4` pada `/api/projects/:file` |
| TC-15 | `server.rs` | `validates_token_from_header_or_query` | Validasi token via `X-Auth-Token` dan `?token=` |
| TC-16 | `server.rs` | `parses_boolean_sync_cli_field` | Parsing field boolean `sync_cli` di `POST /api/config` |
| TC-17 | `agy.rs` | `parses_agy_usage_table` | Parsing output 4-kolom `agy usage` (5-hour & weekly limit + reset time) |
| TC-18 | `agy.rs` | `builds_engine_args_for_all_four_clis` | Pembuatan argumen CLI untuk `agy`, `claude`, `codex`, dan `opencode` dengan isolasi konteks |
| TC-19 | `remotion.rs` | `sanitizes_and_validates_asset_filenames` | Sanitasi nama file aset media (`png/mp3/jpg`) & penolakan path traversal / ekstensi berbahaya |
| TC-20 | `remotion.rs` | `reads_and_writes_props_json` | Baca/tulis `studio/props.json` untuk Mini-Inspector 0-Token |
| TC-21 | `remotion.rs` | `backs_up_and_restores_studio_src` | Auto-backup `studio/src/` sebelum chat dan restore saat klik **Undo** |
| TC-22 | `server.rs` | `percent_decodes_query_filenames` | Decode `%20` / `+` pada query filename upload aset |
| TC-23 | `remotion.rs` | `builds_render_args_without_forcing_system_edge` | Render default tidak memaksa `msedge.exe` (pakai headless shell terisolasi), hanya pakai `--browser-executable` jika di-override |

---

## 2. Manual Beta Smoke Test Checklist

1. **First-Run Tanpa `agy`:** Jalankan `run.exe` di mesin bersih → konfirmasi prompt auto-install muncul dan menjalankan installer resmi Google.
2. **Login Pertama Kali:** Jalankan `run.exe` saat belum login → `agy acp --login` berjalan di terminal → run kedua langsung skip login.
3. **Sync 2-Arah Web UI ↔ `agy` CLI:**
   - Ganti model di Web UI saat `Sync CLI: ON` → cek `~/.gemini/antigravity-cli/settings.json` ikut berubah.
   - Restart `run.exe` → Web UI otomatis memuat model terakhir dari `settings.json`.
4. **Skill Selector:** Pilih `OneTake` atau `Default (Remotion)` → kirim prompt → cek `MainVideo.tsx` teredit tanpa error.
5. **Preview & Export MP4:** Klik **Start Preview** → klik **Export MP4** → file muncul di baris **Takes** dan bisa diputar langsung di monitor stage.
6. **Akses LAN:** Buka URL LAN dari HP di Wi-Fi yang sama → masukkan token → status & Takes terbaca normal.

---

*Created by justadnan*
