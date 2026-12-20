# PadLink

Jadikan HP Android sebagai Stream Deck untuk PC Windows lewat Wi-Fi. Tanpa instal APK: cukup buka halaman di browser HP.

<p align="center">
  <img src="docs/screenshots/hp-utama.png" alt="Halaman Utama di HP" width="220">
  <img src="docs/screenshots/hp-media.png" alt="Halaman Media dengan tombol status" width="220">
  <img src="docs/screenshots/hp-editor.png" alt="Editor tombol multi-aksi di HP" width="220">
</p>

<p align="center">
  <img src="docs/screenshots/pc-jendela.png" alt="Jendela PadLink di PC dalam mode Atur" width="640">
</p>

## Fitur

- **Tombol di HP** dengan halaman (tab) dan ikon sendiri
- **Editor tombol** di HP maupun jendela PadLink di PC, tanpa mengedit JSON
- **Aksi beragam**: tombol keyboard, buka program atau web, ketik teks, dan multi-aksi dengan jeda
- **Tombol status** yang berganti on/off setiap ditekan
- **Ikon sendiri** dari gambar PNG, JPG, WEBP, GIF, atau SVG, serta set ikon bawaan
- **Numpad** untuk angka dan operator

## Cara pakai

1. Unduh `PadLink.exe` dari halaman [Releases](../../releases), lalu jalankan.
2. Jika Windows Firewall bertanya, izinkan hanya jaringan **Private**.
3. Jendela PadLink akan terbuka dan menampilkan QR code.
4. Scan QR dengan HP yang tersambung ke Wi-Fi yang sama. Di Chrome, pilih menu lalu **Tambahkan ke layar utama**.

Jalankan `PadLink.exe --no-window` untuk mode tanpa jendela. QR code dan alamatnya tetap ditampilkan di konsol.

## Mengatur tombol

Ada dua cara:

- **Di HP atau di jendela PadLink**: tekan **✎** di pojok kanan atas untuk masuk ke mode atur. Tekan tombol untuk mengubahnya, **+** untuk menambah, dan **↑ ↓** untuk mengurutkan. Tekan **✓** untuk selesai.
- **Edit `config.json`** di sebelah `PadLink.exe`. Perubahan berlaku setelah halaman dimuat ulang.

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
