<div align="center">

<img src="docs/icon.svg" alt="PadLink icon" width="96" height="96" />

# PadLink

<p>
  <strong>Jadikan HP Android sebagai Stream Deck untuk PC Windows — dibangun dengan Rust.</strong><br />
  <sub>Tanpa instal APK, tanpa langganan. Cukup scan QR lewat Wi-Fi dan langsung kontrol PC dari browser HP.</sub>
</p>

<p>
  <a href="https://github.com/dimstoria/padlink/actions/workflows/ci.yml"><img src="https://github.com/dimstoria/padlink/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/dimstoria/padlink/releases/latest"><img src="https://img.shields.io/github/v/release/dimstoria/padlink?display_name=tag&color=2563eb" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x64-0078D6.svg" alt="Windows x64" />
  <img src="https://img.shields.io/badge/client-Android%20Browser-34A853.svg" alt="Android Browser" />
  <img src="https://img.shields.io/badge/built%20with-Rust-dea584.svg" alt="Built with Rust" />
</p>

<p>
  <a href="https://github.com/dimstoria/padlink/releases/latest"><strong>⬇ Unduh PadLink untuk Windows</strong></a><br />
  <a href="#fitur">Fitur</a> ·
  <a href="#cara-pakai">Cara Pakai</a> ·
  <a href="#mengatur-tombol">Mengatur Tombol</a> ·
  <a href="#keamanan">Keamanan</a> ·
  <a href="#build-dari-sumber">Build</a> ·
  <a href="#lisensi">Lisensi</a>
</p>

</div>

---

<p align="center">
  <img src="docs/preview.png" alt="Pratinjau PadLink di Windows dan HP Android" width="100%" />
</p>

<details>
<summary><strong>Lihat semua tampilan (HP &amp; Desktop)</strong></summary>

<br />

| Utama (HP) | Media (HP) | Editor (HP) |
| :---: | :---: | :---: |
| <img src="docs/screenshots/hp-utama.png" alt="Halaman Utama di HP" width="220" /> | <img src="docs/screenshots/hp-media.png" alt="Halaman Media dengan tombol status" width="220" /> | <img src="docs/screenshots/hp-editor.png" alt="Editor tombol multi-aksi di HP" width="220" /> |

<p align="center">
  <img src="docs/screenshots/pc-jendela.png" alt="Jendela PadLink di PC dalam mode Atur" width="680" /><br />
  <sub>Jendela PadLink di PC (mode Atur)</sub>
</p>

</details>

## Fitur

- **Tombol di HP** dengan halaman (tab) dan ikon sendiri
- **Editor tombol** di HP maupun jendela PadLink di PC, tanpa mengedit JSON
- **Aksi beragam**: tombol keyboard, buka program atau web, ketik teks, dan multi-aksi dengan jeda
- **Tombol status** yang berganti on/off setiap ditekan
- **Ikon sendiri** dari gambar PNG, JPG, WEBP, GIF, atau SVG, serta set ikon bawaan
- **Numpad** untuk angka dan operator

## Cara pakai

1. Unduh **`PadLink-Setup-0.4.0.exe`** (installer Windows tanpa Admin/UAC) dari halaman [Releases](../../releases), lalu pasang. *(Tersedia juga `PadLink.exe` portable.)*
2. Jika Windows Firewall bertanya, izinkan hanya jaringan **Private**.
3. Jendela aplikasi PadLink terbuka tanpa terminal hitam — klik **Hubungkan HP** di pojok kanan atas untuk melihat QR code.
4. Scan QR dengan HP yang tersambung ke Wi-Fi yang sama. Di Chrome, pilih menu lalu **Tambahkan ke layar utama**.
5. Saat jendela ditutup, PadLink tetap aktif di **System Tray** kanan bawah. Klik kanan ikon tray untuk membuka kembali, menampilkan QR, atau **Keluar**.

Semua pengaturan (`config.json` dan folder `icons/`) disimpan rapi di **`%APPDATA%\PadLink\`** sehingga Desktop maupun folder Downloads Anda tetap bersih.

Jalankan `PadLink.exe --no-window` untuk mode konsol tanpa jendela.

## Mengatur tombol

Ada dua cara:

- **Di HP atau di jendela PadLink**: tekan **✎** di pojok kanan atas untuk masuk ke mode atur. Tekan tombol untuk mengubahnya, **+** untuk menambah, dan **↑ ↓** untuk mengurutkan. Tekan **✓** untuk selesai.
- **Edit `%APPDATA%\PadLink\config.json`**. Perubahan berlaku setelah halaman dimuat ulang. *(Mode portable kustom: jalankan `PadLink.exe D:\path\config.json`.)*

Setiap tombol punya satu jenis aksi:

| Field | Contoh | Keterangan |
|---|---|---|
| `keys` | `["ctrl", "c"]` | Kombinasi tombol yang ditekan bersamaan |
| `open` | `"https://example.com"` | Program, file, folder, atau web |
| `text` | `"halo"` | Teks yang diketik |
| `steps` | `[{"kind":"keys","keys":["ctrl","c"]},{"kind":"wait","ms":200},{"kind":"text","text":"halo"}]` | Beberapa langkah berurutan. `wait` maksimal 10000 ms |

Field pelengkap:

| Field | Contoh | Keterangan |
|---|---|---|
| `label` | `"Spotify"` | Nama tombol, harus unik di satu halaman |
| `page` | `"Media"` | Halaman tempat tombol muncul. Kosong berarti `Utama` |
| `icon` | `"🎵"`, `"svg:play"`, `"img:a1b2.png"` | Emoji, ikon bawaan, atau gambar di folder `icons` |
| `color` | `"#16a34a"` | Warna latar tombol |
| `toggle` | `true` | Tombol status on/off |

Contoh satu tombol:

```json
{ "label": "Spotify", "icon": "svg:play", "color": "#16a34a", "page": "Media", "open": "spotify:" }
```

Ikon bawaan yang tersedia: `tick`, `bookmark`, `heart`, `chat`, `play`, `prev`, `star`, `bag`, `discount`, `folder`, `lock`, `location`, `edit`, `calendar`, `menu`, `show`, `paper`, `camera`, `wallet`, `voldown`, dan `volup`.

## Keamanan

- Sambungan **tidak dienkripsi** (HTTP biasa di jaringan lokal). Pakai hanya di jaringan rumah yang tepercaya.
- Semua permintaan memakai token dari QR code. Permintaan tanpa token ditolak.
- Port dan token tidak bisa diubah dari editor, supaya HP tidak terputus secara tidak sengaja.
- Jangan bagikan QR code, URL dengan token, atau `config.json`.

## Build dari sumber

Butuh Rust (edition 2024) dan WebView2 Runtime, yang sudah ada di Windows 10 dan 11 modern.

```
cargo test
cargo build --release
```

Hasilnya ada di `target\release\padlink.exe`.

## Rilis versi baru

Naikkan `version` di `Cargo.toml`, build, lalu buat GitHub Release dengan tag `vX.Y.Z`.

## Dokumen

Desain dan rencana perubahan ada di folder [`docs/superpowers`](docs/superpowers).

## Lisensi

Seluruh kode sumber proyek ini dirilis di bawah [MIT License](LICENSE) — Copyright © 2026 DmsLabs.
