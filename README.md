# PadLink

Jadikan HP Android sebagai Stream Deck untuk PC Windows lewat Wi-Fi. Tanpa instal APK.

<img src="docs/tampilan.png" alt="Tampilan PadLink di HP" width="300">

## Cara pakai

1. Unduh `PadLink.exe` dari halaman Releases, lalu jalankan.
2. Jika Windows Firewall bertanya, izinkan hanya jaringan **Private**.
3. Scan QR dengan HP yang tersambung ke jaringan yang sama.
4. Di Chrome, pilih menu lalu **Tambahkan ke layar utama**.

## Mengatur tombol

Edit `config.json` di sebelah `PadLink.exe`, lalu muat ulang halaman di HP.

```json
{ "label": "Spotify", "icon": "🎵", "color": "#16a34a", "page": "Media", "open": "spotify:" }
```

Isi salah satu dari `open` (program atau web), `keys` (kombinasi tombol), atau `text` (ketik teks).

## Keamanan

- Sambungan tidak dienkripsi. Pakai hanya di jaringan rumah yang tepercaya.
- Jangan bagikan QR, kode, atau `config.json`.

## Build dari sumber

```
cargo test
cargo build --release
```

## Rilis versi baru

Naikkan `version` di `Cargo.toml`, build, lalu buat GitHub Release dengan tag `vX.Y.Z`.
