# SQL PvP

A SQL duel for 2 to 5 players across 6 levels. Level 1 lasts 1 minute, level 2 lasts 2 minutes, and so on up to level 6. The first player to submit a correct query scores a point.

In every match, 2 to 4 random levels are fill-in-the-blank: the query is already there and players complete
the missing parts. On the other levels, players write the full query.

With 4 or 5 players, every fill-in level is automatically played in two teams, reshuffled each time (2v2 or 3v2).
The blanks are split among teammates, the query can only be submitted once all of them are filled, and every
member of the winning team scores 1 point. All other levels, and matches with 2 or 3 players, are always played solo.

- `server/`: Rust, Axum, WebSocket. Player SQL runs in a throwaway SQLite database that only allows `SELECT`.
- `web/`: React, Vite, Tailwind, shadcn/ui.

## Run locally

Run each line in its own terminal, from the project root:

```
cd server && cargo run
cd web && npm install && npm run dev
```

Open http://localhost:5173 in two browser windows (not a duplicated tab).

## Tests

```
cd server && cargo test
cd server && node e2e.mjs         # needs a running server
cd server && node e2e-teams.mjs   # same, for team rounds
```

## Play over the internet (free)

```
pwsh -ExecutionPolicy Bypass -File .\play.ps1
```

The script prints a Cloudflare Tunnel link that anyone can open. Your computer has to stay on,
and the link changes every time you rerun the script.

## Deploy (alternative)

1. Push this folder to GitHub.
2. Render: New > Blueprint, then pick the repo. `render.yaml` takes care of the rest.
3. Vercel: import the same repo, set Root Directory to `web`, then set the environment variable
   `VITE_WS_URL` to `wss://YOUR-SERVER.onrender.com/ws`.

Rooms are kept in memory: matches are lost if the server restarts, and only one server instance can run.

## Adding questions

Questions and their data live in `server/src/questions/`, one file per database. Each level in a match
uses a different database. Add a question to one of the files, then run `cargo test`. The tests make sure
its answer is valid, unambiguous, and gives a different result on the hidden data (`HIDDEN`).
