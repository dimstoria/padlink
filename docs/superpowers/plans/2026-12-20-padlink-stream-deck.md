# PadLink Stream Deck Implementation Plan

> **For agentic workers:** Eksekusi dilakukan inline (Native) di sesi ini. Langkah memakai checkbox (`- [ ]`).

**Goal:** Membuat PadLink seperti Stream Deck: editor tombol di web (A), jendela desktop yang memuat editor yang sama (B), dan fitur multi-aksi, tombol toggle, serta umpan balik (C).

**Architecture:** Server HTTP tetap di thread terpisah. Endpoint baru `GET/PUT /api/config` (token wajib) membaca dan menulis config dengan validasi dan penulisan atomik. Main thread menjalankan jendela `tao` + `wry` yang memuat `http://127.0.0.1:<port>/`. Halaman web punya mode "Atur" untuk mengedit tombol.

**Tech Stack:** Rust 2024, tiny_http, enigo, serde_json, tao, wry (WebView2), HTML/JS vanilla.

**Spec:** `docs/superpowers/specs/2026-12-20-padlink-stream-deck-design.md`

## Global Constraints

- Config v0.1.0 tetap terbaca tanpa perubahan.
- Setiap tombol memiliki tepat satu bentuk aksi: `keys`, `open`, `text`, atau `steps`.
- `PUT /api/config` menolak body > 64 KB dan config yang tidak valid.
- Token minimal 16 karakter.

## Review Focus

1. Config JSON rusak saat disimpan ulang → penulisan atomik, file lama tidak hilang.
2. Dua tombol dengan label sama di halaman sama → ditolak validasi.
3. Tombol punya dua aksi sekaligus (`keys` dan `text`) → ditolak validasi.
4. Langkah `wait` dengan nilai negatif atau terlalu besar (> 10000 ms) → ditolak.
5. Permintaan `PUT` tanpa token → 401, config tidak berubah.

## Tasks

### Task 1: Model config baru dan validasi
- Files: Modify `src/config.rs`
- Interfaces: `Button { ..., steps: Vec<Step>, toggle: bool }`, `enum Step { Keys(Vec<String>), Text(String), Open(String), Wait(u64) }` (serde dengan `kind`), `validate(&Config) -> Result<(), String>`, `save(&Path, &Config) -> Result<(), String>`
- Tests: config v0.1.0 lolos; dua aksi ditolak; label duplikat per halaman ditolak; wait > 10000 ditolak; save lalu load menghasilkan config sama.

### Task 2: Menjalankan multi-aksi
- Files: Modify `src/actions.rs`
- Interfaces: `run` memanggil `run_steps` jika `steps` tidak kosong; `Step::Wait` memakai `std::thread::sleep`.

### Task 3: Server, endpoint config, dan jendela desktop
- Files: Modify `src/main.rs`, `Cargo.toml`
- Interfaces: `GET /api/config`, `PUT /api/config`; `/api/buttons` tetap dipakai halaman tombol. Server di thread terpisah; `Enigo` dibuat di thread server.

### Task 4: Editor web dan tombol toggle
- Files: Modify `web/index.html`
- Interfaces: mode "Atur" memanggil `GET /api/config` dan `PUT /api/config`. Toggle disimpan di localStorage per label.

## Keputusan saya (bukan dari pemilik)

- Editor memakai tombol ↑ ↓ untuk mengurutkan, bukan drag-and-drop, agar sederhana dan jalan di sentuhan.
- Tombol status hanya mencatat toggle terakhir di HP; tidak membaca status Windows.
- Tombol "kembali" tidak ditambahkan karena navigasi halaman sudah berupa tab.
