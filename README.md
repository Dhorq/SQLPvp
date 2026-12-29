# SQL PvP

Duel SQL untuk 2 sampai 5 pemain, 6 level. Level 1 berdurasi 1 menit, level 2 berdurasi 2 menit, dan seterusnya sampai level 6. Yang lebih dulu mengirim query benar mendapat poin.

- `server/`: Rust, Axum, WebSocket. SQL pemain dijalankan di SQLite sementara yang hanya boleh `SELECT`.
- `web/`: React, Vite, Tailwind, shadcn/ui.

## Jalan di lokal

```
cd server && cargo run
cd web && npm install && npm run dev
```

Buka http://localhost:5173 di dua jendela browser (bukan duplikat tab).

## Tes

```
cd server && cargo test
cd server && node e2e.mjs     # butuh server yang sedang jalan
```

## Main lewat internet (gratis)

```
pwsh -ExecutionPolicy Bypass -File .\play.ps1
```

Skrip ini menampilkan link Cloudflare Tunnel yang bisa dibuka siapa saja. Komputer harus tetap menyala,
dan link berubah setiap kali skrip dijalankan ulang.

## Deploy (alternatif)

1. Push folder ini ke GitHub.
2. Render: New > Blueprint, pilih repo. `render.yaml` sudah mengatur sisanya.
3. Vercel: import repo yang sama, Root Directory `web`, lalu isi environment variable
   `VITE_WS_URL` dengan `wss://NAMA-SERVER.onrender.com/ws`.

Room disimpan di memori: pertandingan hilang kalau server restart, dan server hanya boleh satu instance.

## Menambah soal

Soal dan datanya ada di `server/src/questions/`, satu file per database. Setiap level dalam satu pertandingan
memakai database yang berbeda. Tambahkan soal di salah satu file, lalu jalankan `cargo test`. Tes memastikan
jawabannya valid, tidak ambigu, dan berbeda di data tersembunyi (`HIDDEN`).
