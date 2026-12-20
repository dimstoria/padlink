# PadLink: Stream Deck lengkap (Design)

Tanggal: 2026-12-20
Status: Disetujui pemilik untuk dibangun (pilihan A + B + C)

## Tujuan

HP Android jadi Stream Deck untuk PC yang bisa diatur tanpa mengedit JSON, dengan
aksi yang lebih kaya (multi-aksi, tombol status, umpan balik) seperti Stream Deck asli.

## Non-tujuan

- Tidak memakai Tauri atau framework UI berat untuk jendela desktop.
- Tidak mengubah format `config.json` lama secara tidak kompatibel: file v0.1.0 harus
  tetap terbaca.
- Tidak membaca status sistem nyata (misalnya status mute Windows) pada versi ini.
  Tombol status hanya mengingat kondisi toggle terakhir yang ditekan.

## Anti-tujuan

- Tidak membuka editor tanpa token. Semua endpoint konfigurasi tetap memakai `X-Token`.
- Tidak menjalankan aksi dari data yang tidak tervalidasi.

## Pilihan yang diambil (A + B + C)

- **A. Editor di web (mode edit)**: halaman yang sama dengan mode "Atur". Dipakai dari HP
  maupun browser PC. Perubahan disimpan lewat `PUT /api/config`, yang memvalidasi
  seluruh config sebelum menulis file.
- **B. Jendela desktop**: aplikasi memunculkan jendela native (crate `tao` + `wry`,
  memakai WebView2 yang sudah terpasang) yang memuat halaman editor yang sama. Jadi
  tidak ada UI kedua; B hanya bungkus dari A. Dipilih `wry` langsung, bukan Tauri,
  agar build tetap ringan.
- **C. Fitur Stream Deck**:
  - Multi-aksi: field `steps` berisi daftar langkah (`keys`, `text`, `open`, `wait` dalam
    milidetik). Berjalan berurutan di PC.
  - Tombol status (toggle): field `toggle: true`. Tampilan berganti antara dua keadaan
    (`on` / `off`) saat ditekan. Keadaan disimpan di sisi HP.
  - Umpan balik: animasi tekan dan getar sudah ada; ditambah tanda status pada tombol.
  - Navigasi halaman: tombol "kembali" untuk berpindah antar halaman folder.

## Kompatibilitas config

Field lama (`keys`, `open`, `text`) tetap berfungsi. Tombol hanya boleh memiliki salah
satu bentuk aksi: `keys`, `open`, `text`, atau `steps`. Validasi menolak kombinasi lain.

## Keamanan

- `PUT /api/config` memakai token dan menolak body lebih dari 64 KB.
- Config yang ditulis harus lolos validasi (port valid, token minimal 16 karakter,
  nama tombol unik per halaman, aksi tombol tepat satu bentuk).
- Penulisan memakai file sementara lalu ganti nama, agar file tidak rusak jika mati di tengah.

## Yang dibiarkan untuk pembangun

- Susunan CSS detail dan ukuran grid.
- Format pesan kesalahan selain yang disebut di atas.
