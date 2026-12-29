# SQL PvP

Duel SQL dua pemain, 5 ronde. Yang lebih dulu mengirim query benar mendapat poin.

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

## Deploy

1. Push folder ini ke GitHub.
2. Render: New > Blueprint, pilih repo. `render.yaml` sudah mengatur sisanya.
3. Vercel: import repo yang sama, Root Directory `web`, lalu isi environment variable
   `VITE_WS_URL` dengan `wss://NAMA-SERVER.onrender.com/ws`.

Room disimpan di memori: pertandingan hilang kalau server restart, dan server hanya boleh satu instance.

## Menambah soal

Tambahkan entri di `server/src/questions.rs`, lalu jalankan `cargo test`. Tes memastikan jawabannya valid
dan data tersembunyi (`HIDDEN`) menghasilkan jawaban berbeda.
