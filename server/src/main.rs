mod judge;
mod puzzle;
mod questions;

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, LazyLock, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
    routing::get,
};
use rand::{RngExt, seq::SliceRandom};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{Semaphore, mpsc};

use judge::judge;
use puzzle::Template;
use questions::{DATABASES, Pick};

const BREAK_TIME: Duration = Duration::from_secs(10);
const RECONNECT_TIME: Duration = Duration::from_secs(30);
const SUBMIT_GAP: Duration = Duration::from_millis(500);
/// Satu pertandingan berisi satu soal acak dari setiap level.
const LEVELS: u8 = 6;
const MIN_PLAYERS: usize = 2;
const MAX_PLAYERS: usize = 5;
/// Mulai jumlah ini, soal isian dikerjakan dalam dua tim acak.
const MIN_FOR_TEAMS: usize = 4;
const MAX_BLANK: usize = 200;
const MAX_ROOMS: usize = 500;

/// Soal dalam bentuk yang dikirim ke browser, dihitung sekali saat server mulai.
static VIEWS: LazyLock<HashMap<Pick, Value>> = LazyLock::new(|| {
    let tables: Vec<_> = DATABASES.iter().map(judge::tables).collect();
    Pick::all()
        .map(|p| {
            let q = p.question();
            let view = json!({
                "title": q.title, "prompt": q.prompt, "level": q.level,
                "seconds": round_time(q.level).as_secs(), "ordered": q.ordered,
                "expected": judge::expected(p), "database": p.db().name, "tables": tables[p.db],
            });
            (p, view)
        })
        .collect()
});

type Tx = mpsc::UnboundedSender<String>;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ClientMsg {
    Create { name: String },
    Join { code: String, name: String },
    Rejoin { code: String, token: String },
    Start,
    Submit { #[serde(default)] sql: String },
    Fill { blank: usize, text: String },
    Lobby,
    Leave,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Lobby,
    Playing,
    Break,
    Finished,
}

impl Status {
    fn name(self) -> &'static str {
        match self {
            Status::Lobby => "lobby",
            Status::Playing => "playing",
            Status::Break => "break",
            Status::Finished => "finished",
        }
    }
}

struct Player {
    token: String,
    name: String,
    score: u32,
    attempts: u32,
    /// Nomor tim di ronde tim. Di ronde lain setiap pemain punya nomor sendiri.
    side: usize,
    /// None selama koneksi terputus.
    tx: Option<Tx>,
}

/// Soal isian satu ronde. Semua pihak mendapat bagian kosong yang sama.
struct Puzzle {
    template: Template,
    /// Isian per pihak, lalu per bagian kosong.
    values: Vec<Vec<String>>,
    /// Token pemegang setiap bagian kosong, per pihak.
    owners: Vec<Vec<String>>,
}

struct RoundResult {
    winner: Option<String>,
    side: Option<usize>,
    sql: Option<String>,
}

struct Room {
    code: String,
    players: Vec<Player>,
    status: Status,
    deck: Vec<Pick>,
    /// Ronde mana saja yang berupa soal isian.
    fill_rounds: Vec<bool>,
    puzzle: Option<Puzzle>,
    /// Apakah ronde ini dimainkan dalam tim.
    teams: bool,
    round: usize,
    deadline: Instant,
    /// Naik setiap ganti fase, supaya timer dan penilaian lama diabaikan.
    phase: u64,
    result: Option<RoundResult>,
}

impl Room {
    fn enter(&mut self, status: Status, time: Duration) -> u64 {
        self.status = status;
        self.phase += 1;
        self.deadline = Instant::now() + time;
        self.phase
    }

    fn online(&self, token: &str) -> bool {
        self.players.iter().any(|p| p.token == token && p.tx.is_some())
    }

    /// Bagian milik pemain yang terputus boleh diisi teman setimnya.
    fn can_edit(&self, puzzle: &Puzzle, player: &Player, blank: usize) -> bool {
        let owner = &puzzle.owners[player.side][blank];
        *owner == player.token || !self.online(owner)
    }

    /// Isian pihak sendiri, dan hanya jumlah yang terisi untuk semua pihak.
    fn fills(puzzle: &Puzzle, side: usize) -> Value {
        let filled: Vec<usize> =
            puzzle.values.iter().map(|v| v.iter().filter(|t| !t.trim().is_empty()).count()).collect();
        json!({ "values": puzzle.values[side], "filled": filled })
    }

    fn puzzle_view(&self, player: &Player) -> Option<Value> {
        let puzzle = self.puzzle.as_ref()?;
        let blanks: Vec<_> = puzzle.owners[player.side]
            .iter()
            .enumerate()
            .map(|(i, owner)| {
                let name = self.players.iter().find(|p| p.token == *owner).map(|p| &p.name);
                json!({
                    "owner": name, "mine": *owner == player.token,
                    "editable": self.can_edit(puzzle, player, i), "words": puzzle.template.words[i],
                })
            })
            .collect();
        Some(json!({ "parts": puzzle.template.parts, "blanks": blanks }))
    }

    fn broadcast(&self) {
        let question = (self.status != Status::Lobby).then(|| &VIEWS[&self.deck[self.round]]);
        // Jawaban hanya dikirim setelah ronde selesai.
        let result = self.result.as_ref().map(|r| {
            json!({
                "winner": r.winner, "side": r.side, "sql": r.sql,
                "answer": self.deck[self.round].question().answer,
            })
        });
        let players: Vec<_> = self
            .players
            .iter()
            .map(|p| {
                json!({
                    "name": p.name, "score": p.score, "attempts": p.attempts,
                    "side": p.side, "online": p.tx.is_some(),
                })
            })
            .collect();
        for (i, p) in self.players.iter().enumerate() {
            send(p.tx.as_ref(), json!({
                "type": "state", "code": self.code, "you": i, "status": self.status.name(),
                "maxPlayers": MAX_PLAYERS,
                "round": self.round + 1, "rounds": self.deck.len(), "players": players, "teams": self.teams,
                "question": question, "result": result, "phase": self.phase,
                "puzzle": self.puzzle_view(p),
                "fills": self.puzzle.as_ref().map(|z| Self::fills(z, p.side)),
                "remainingMs": self.deadline.saturating_duration_since(Instant::now()).as_millis() as u64,
            }));
        }
    }

    /// Ronde tim membagi pemain secara acak ke dua tim serata mungkin. Selain itu semua bermain sendiri.
    fn assign_sides(&mut self, teams: bool) {
        self.teams = teams;
        let mut order: Vec<usize> = (0..self.players.len()).collect();
        if teams {
            order.shuffle(&mut rand::rng());
        }
        for (i, p) in order.into_iter().enumerate() {
            self.players[p].side = if teams { i % 2 } else { i };
        }
    }

    fn team_size(&self, side: usize) -> usize {
        self.players.iter().filter(|p| p.side == side).count()
    }

    fn back_to_lobby(&mut self) {
        self.enter(Status::Lobby, Duration::ZERO);
        self.result = None;
        self.puzzle = None;
        self.teams = false;
        self.players.iter_mut().for_each(|p| p.score = 0);
    }

    fn new_puzzle(&self) -> Puzzle {
        let mut rng = rand::rng();
        let count = if self.teams {
            // Setiap anggota tim kebagian minimal satu.
            self.team_size(0).max(self.team_size(1)) + rng.random_range(0..=1)
        } else {
            rng.random_range(1..=4)
        };
        let template = puzzle::make(self.deck[self.round].question().answer, count, &mut rng);
        let blanks = template.words.len();
        let sides = self.players.iter().map(|p| p.side + 1).max().unwrap_or(0);
        let owners = (0..sides)
            .map(|side| {
                let mut members: Vec<&Player> = self.players.iter().filter(|p| p.side == side).collect();
                members.shuffle(&mut rng);
                (0..blanks)
                    .map(|b| members.get(b % members.len().max(1)).map(|p| p.token.clone()).unwrap_or_default())
                    .collect()
            })
            .collect();
        Puzzle { template, values: vec![vec![String::new(); blanks]; sides], owners }
    }
}

struct App {
    rooms: Mutex<HashMap<String, Room>>,
    /// Soal yang sudah keluar di semua room, supaya pertandingan berikutnya dapat soal baru.
    seen: Mutex<HashSet<Pick>>,
    /// Membatasi query yang berjalan bersamaan.
    judges: Semaphore,
}

type Shared = Arc<App>;

impl App {
    fn rooms(&self) -> MutexGuard<'_, HashMap<String, Room>> {
        self.rooms.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn send(tx: Option<&Tx>, msg: Value) {
    if let Some(tx) = tx {
        let _ = tx.send(msg.to_string());
    }
}

fn error(tx: &Tx, message: &str) {
    send(Some(tx), json!({ "type": "error", "message": message }));
}

/// Level 1 dapat 1 menit, level 2 dapat 2 menit, dan seterusnya.
fn round_time(level: u8) -> Duration {
    Duration::from_secs(60 * u64::from(level))
}

fn new_code() -> String {
    // Tanpa huruf dan angka yang mirip (0/O, 1/I/L).
    const CHARS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut rng = rand::rng();
    (0..5).map(|_| CHARS[rng.random_range(0..CHARS.len())] as char).collect()
}

/// Satu soal per level, masing-masing dari database yang berbeda.
fn random_deck(rng: &mut impl RngExt, seen: &HashSet<Pick>) -> Vec<Pick> {
    let mut order: Vec<usize> = (0..DATABASES.len()).collect();
    order.shuffle(rng);
    (1..=LEVELS)
        .zip(order)
        .map(|(level, db)| {
            let mut pool: Vec<Pick> = Pick::all().filter(|p| p.db == db && p.question().level == level).collect();
            if pool.iter().any(|p| !seen.contains(p)) {
                pool.retain(|p| !seen.contains(p));
            }
            pool[rng.random_range(0..pool.len())]
        })
        .collect()
}

/// Mencari susunan tanpa soal yang sudah pernah keluar. Kalau bank soal habis, mulai dari awal.
fn new_deck(seen: &mut HashSet<Pick>) -> Vec<Pick> {
    let mut rng = rand::rng();
    let fresh = (0..500)
        .map(|_| random_deck(&mut rng, seen))
        .find(|deck| deck.iter().all(|p| !seen.contains(p)));
    let deck = fresh.unwrap_or_else(|| {
        seen.clear();
        random_deck(&mut rng, seen)
    });
    seen.extend(&deck);
    deck
}

/// Beberapa ronde acak menjadi soal isian, sisanya menulis query penuh.
fn new_fill_rounds(rounds: usize) -> Vec<bool> {
    let mut rng = rand::rng();
    let count = rng.random_range(2..=4);
    let mut fill: Vec<bool> = (0..rounds).map(|i| i < count).collect();
    fill.shuffle(&mut rng);
    fill
}

/// Memulai fase baru dan menjadwalkan akhirnya.
fn enter_phase(app: &Shared, room: &mut Room, status: Status, time: Duration) {
    let phase = room.enter(status, time);
    room.broadcast();
    let (app, code) = (app.clone(), room.code.clone());
    tokio::spawn(async move {
        tokio::time::sleep(time).await;
        let mut rooms = app.rooms();
        let Some(room) = rooms.get_mut(&code).filter(|r| r.phase == phase) else { return };
        match room.status {
            Status::Playing => end_round(&app, room, RoundResult { winner: None, side: None, sql: None }),
            Status::Break if room.round + 1 < room.deck.len() => {
                room.round += 1;
                start_round(&app, room);
            }
            Status::Break => {
                room.enter(Status::Finished, Duration::ZERO);
                room.teams = false;
                room.puzzle = None;
                room.broadcast();
            }
            _ => {}
        }
    });
}

fn start_round(app: &Shared, room: &mut Room) {
    room.result = None;
    room.players.iter_mut().for_each(|p| p.attempts = 0);
    let fill = room.fill_rounds[room.round];
    room.assign_sides(fill && room.players.len() >= MIN_FOR_TEAMS);
    room.puzzle = fill.then(|| room.new_puzzle());
    let time = round_time(room.deck[room.round].question().level);
    enter_phase(app, room, Status::Playing, time);
}

fn end_round(app: &Shared, room: &mut Room, result: RoundResult) {
    room.result = Some(result);
    enter_phase(app, room, Status::Break, BREAK_TIME);
}

/// Identitas pemain di satu koneksi.
#[derive(Clone)]
struct Seat {
    code: String,
    token: String,
}

fn sit(room: &mut Room, name: String, tx: &Tx) -> Seat {
    let token = format!("{:032x}", rand::random::<u128>());
    room.players.push(Player { token: token.clone(), name, score: 0, attempts: 0, side: 0, tx: Some(tx.clone()) });
    welcome(room, &token, tx)
}

fn welcome(room: &Room, token: &str, tx: &Tx) -> Seat {
    send(Some(tx), json!({ "type": "joined", "code": room.code, "token": token }));
    room.broadcast();
    Seat { code: room.code.clone(), token: token.into() }
}

fn clean_name(name: &str) -> Option<String> {
    let name: String = name.trim().chars().filter(|c| !c.is_control()).take(16).collect();
    (!name.is_empty()).then_some(name)
}

fn create(app: &App, name: &str, tx: &Tx) -> Result<Seat, &'static str> {
    let name = clean_name(name).ok_or("Enter your name first.")?;
    let mut rooms = app.rooms();
    if rooms.len() >= MAX_ROOMS {
        return Err("The server is full, try again later.");
    }
    let code = std::iter::repeat_with(new_code).find(|c| !rooms.contains_key(c)).unwrap();
    let room = rooms.entry(code.clone()).or_insert(Room {
        code,
        players: vec![],
        status: Status::Lobby,
        deck: vec![],
        fill_rounds: vec![],
        puzzle: None,
        teams: false,
        round: 0,
        deadline: Instant::now(),
        phase: 0,
        result: None,
    });
    Ok(sit(room, name, tx))
}

fn join(app: &App, code: &str, name: &str, tx: &Tx) -> Result<Seat, &'static str> {
    let name = clean_name(name).ok_or("Enter your name first.")?;
    let mut rooms = app.rooms();
    let room = rooms.get_mut(&code.trim().to_uppercase()).ok_or("Room not found.")?;
    if matches!(room.status, Status::Playing | Status::Break) {
        return Err("This match has already started.");
    }
    if room.players.len() >= MAX_PLAYERS {
        return Err("Room is full.");
    }
    if room.players.iter().any(|p| p.name.eq_ignore_ascii_case(&name)) {
        return Err("Someone in this room already uses that name.");
    }
    Ok(sit(room, name, tx))
}

fn rejoin(app: &App, code: &str, token: &str, tx: &Tx) -> Option<Seat> {
    let mut rooms = app.rooms();
    let room = rooms.get_mut(code)?;
    room.players.iter_mut().find(|p| p.token == token)?.tx = Some(tx.clone());
    Some(welcome(room, token, tx))
}

fn start(app: &Shared, seat: &Seat) -> Result<(), &'static str> {
    let mut rooms = app.rooms();
    let room = rooms.get_mut(&seat.code).ok_or("This room is closed.")?;
    if !matches!(room.status, Status::Lobby | Status::Finished) {
        return Ok(());
    }
    if room.players.iter().filter(|p| p.tx.is_some()).count() < MIN_PLAYERS {
        return Err("Wait for at least one more player.");
    }
    room.deck = new_deck(&mut app.seen.lock().unwrap_or_else(|e| e.into_inner()));
    room.fill_rounds = new_fill_rounds(room.deck.len());
    room.round = 0;
    room.players.iter_mut().for_each(|p| p.score = 0);
    start_round(app, room);
    Ok(())
}

fn reopen_lobby(app: &App, seat: &Seat) {
    let mut rooms = app.rooms();
    if let Some(room) = rooms.get_mut(&seat.code).filter(|r| r.status == Status::Finished) {
        room.back_to_lobby();
        room.broadcast();
    }
}

fn fill(app: &App, seat: &Seat, blank: usize, text: &str) -> Result<(), &'static str> {
    let mut rooms = app.rooms();
    let Some(room) = rooms.get_mut(&seat.code).filter(|r| r.status == Status::Playing) else { return Ok(()) };
    let Some(player) = room.players.iter().find(|p| p.token == seat.token) else { return Ok(()) };
    let Some(puzzle) = room.puzzle.as_ref().filter(|z| blank < z.template.words.len()) else { return Ok(()) };
    if !room.can_edit(puzzle, player, blank) {
        return Err("A teammate is filling that blank.");
    }
    // Komentar bisa mematikan sisa query, jadi satu orang bisa melewati bagian temannya.
    if ["--", "/*", ";"].iter().any(|bad| text.contains(bad)) {
        return Err("Comments and semicolons are not allowed in a blank.");
    }
    let side = player.side;
    let text = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_BLANK).collect();
    room.puzzle.as_mut().unwrap().values[side][blank] = text;
    let puzzle = room.puzzle.as_ref().unwrap();
    for p in &room.players {
        send(p.tx.as_ref(), json!({ "type": "fills", "phase": room.phase, "fills": Room::fills(puzzle, p.side) }));
    }
    Ok(())
}

async fn submit(app: &Shared, seat: &Seat, sql: String, tx: &Tx) {
    let (phase, pick, sql) = {
        let rooms = app.rooms();
        let Some(room) = rooms.get(&seat.code).filter(|r| r.status == Status::Playing) else { return };
        let Some(player) = room.players.iter().find(|p| p.token == seat.token) else { return };
        let sql = match &room.puzzle {
            Some(puzzle) => {
                let values = &puzzle.values[player.side];
                if values.iter().any(|v| v.trim().is_empty()) {
                    return error(tx, "Fill in every blank first.");
                }
                puzzle.template.fill(values)
            }
            None => sql,
        };
        (room.phase, room.deck[room.round], sql)
    };
    let verdict = {
        let _permit = app.judges.acquire().await;
        let sql = sql.clone();
        tokio::task::spawn_blocking(move || judge(pick, &sql)).await
    };
    let Ok(verdict) = verdict else { return error(tx, "Checking failed, try again.") };

    let mut rooms = app.rooms();
    let Some(room) = rooms.get_mut(&seat.code).filter(|r| r.phase == phase) else { return };
    let Some(player) = room.players.iter_mut().find(|p| p.token == seat.token) else { return };
    player.attempts += 1;
    let side = player.side;
    // Isian dikerjakan bersama, jadi hasilnya untuk satu tim. Query penuh hanya untuk penulisnya.
    let shared = room.puzzle.is_some();
    for p in room.players.iter().filter(|p| p.token == seat.token || (shared && p.side == side)) {
        send(p.tx.as_ref(), json!({ "type": "verdict", "verdict": verdict }));
    }
    if !verdict.correct {
        return room.broadcast();
    }
    // Di ronde tim, setiap anggota tim yang menang mendapat poin.
    let mut names = Vec::new();
    for p in room.players.iter_mut().filter(|p| p.side == side) {
        p.score += 1;
        names.push(p.name.as_str());
    }
    let winner = names.join(", ");
    end_round(app, room, RoundResult { winner: Some(winner), side: Some(side), sql: Some(sql) });
}

fn remove(app: &App, seat: &Seat) {
    let mut rooms = app.rooms();
    let Some(room) = rooms.get_mut(&seat.code) else { return };
    let before = room.players.len();
    room.players.retain(|p| p.token != seat.token);
    if room.players.len() == before {
        return;
    }
    if room.players.is_empty() {
        rooms.remove(&seat.code);
        return;
    }
    // Pertandingan tetap jalan selama pemainnya masih cukup.
    if room.status == Status::Lobby || room.players.len() < MIN_PLAYERS {
        room.back_to_lobby();
    }
    room.broadcast();
}

/// Koneksi putus: beri waktu untuk kembali sebelum pemain dikeluarkan.
fn disconnect(app: &Shared, seat: Seat, tx: &Tx) {
    {
        let mut rooms = app.rooms();
        let Some(room) = rooms.get_mut(&seat.code) else { return };
        let Some(p) = room.players.iter_mut().find(|p| p.token == seat.token) else { return };
        // Pemain mungkin sudah tersambung lagi lewat koneksi baru.
        if !p.tx.as_ref().is_some_and(|t| t.same_channel(tx)) {
            return;
        }
        p.tx = None;
        room.broadcast();
    }
    let app = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(RECONNECT_TIME).await;
        let gone = app
            .rooms()
            .get(&seat.code)
            .is_some_and(|r| r.players.iter().any(|p| p.token == seat.token && p.tx.is_none()));
        if gone {
            remove(&app, &seat);
        }
    });
}

async fn connection(mut socket: WebSocket, app: Shared) {
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let mut seat: Option<Seat> = None;
    let mut last_submit: Option<Instant> = None;
    let mut ping = tokio::time::interval(Duration::from_secs(20));
    let mut last_seen = Instant::now();

    loop {
        let incoming = tokio::select! {
            Some(out) = rx.recv() => {
                if socket.send(Message::Text(out.into())).await.is_err() { break }
                continue;
            }
            _ = ping.tick() => {
                if last_seen.elapsed() > Duration::from_secs(50)
                    || socket.send(Message::Ping(Default::default())).await.is_err() { break }
                continue;
            }
            msg = socket.recv() => msg,
        };
        last_seen = Instant::now();
        let text = match incoming {
            Some(Ok(Message::Text(t))) => t,
            Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
            Some(Ok(_)) => continue,
        };
        let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) else {
            error(&tx, "Unknown message.");
            continue;
        };
        match (msg, seat.clone()) {
            (ClientMsg::Create { name }, None) => match create(&app, &name, &tx) {
                Ok(s) => seat = Some(s),
                Err(e) => error(&tx, e),
            },
            (ClientMsg::Join { code, name }, None) => match join(&app, &code, &name, &tx) {
                Ok(s) => seat = Some(s),
                Err(e) => error(&tx, e),
            },
            (ClientMsg::Rejoin { code, token }, None) => {
                seat = rejoin(&app, &code, &token, &tx);
                if seat.is_none() {
                    send(Some(&tx), json!({ "type": "expired" }));
                }
            }
            (ClientMsg::Start, Some(s)) => {
                if let Err(e) = start(&app, &s) {
                    error(&tx, e);
                }
            }
            (ClientMsg::Submit { sql }, Some(s)) => {
                if last_submit.is_some_and(|t| t.elapsed() < SUBMIT_GAP) {
                    error(&tx, "Too fast, wait a moment.");
                    continue;
                }
                last_submit = Some(Instant::now());
                submit(&app, &s, sql, &tx).await;
            }
            (ClientMsg::Fill { blank, text }, Some(s)) => {
                if let Err(e) = fill(&app, &s, blank, &text) {
                    error(&tx, e);
                }
            }
            (ClientMsg::Lobby, Some(s)) => reopen_lobby(&app, &s),
            (ClientMsg::Leave, Some(s)) => {
                remove(&app, &s);
                seat = None;
            }
            _ => {}
        }
    }
    if let Some(seat) = seat {
        disconnect(&app, seat, &tx);
    }
}

async fn ws(upgrade: WebSocketUpgrade, State(app): State<Shared>) -> Response {
    upgrade.max_message_size(16 * 1024).on_upgrade(|socket| connection(socket, app))
}

#[tokio::main]
async fn main() {
    LazyLock::force(&VIEWS);
    let app = Arc::new(App { rooms: Mutex::default(), seen: Mutex::default(), judges: Semaphore::new(4) });
    let router = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(ws))
        .with_state(app);
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await.expect("port tidak bisa dipakai");
    println!("Server jalan di http://localhost:{port}");
    axum::serve(listener, router).await.expect("server berhenti");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_rises_in_level_and_never_repeats_a_database() {
        let deck = new_deck(&mut HashSet::new());
        let levels: Vec<u8> = deck.iter().map(|p| p.question().level).collect();
        assert_eq!(levels, [1, 2, 3, 4, 5, 6]);
        let minutes: Vec<u64> = levels.iter().map(|&l| round_time(l).as_secs() / 60).collect();
        assert_eq!(minutes, [1, 2, 3, 4, 5, 6]);
        assert_eq!(deck.iter().map(|p| p.db).collect::<HashSet<_>>().len(), 6);
    }

    #[test]
    fn matches_in_a_row_get_new_questions() {
        for _ in 0..50 {
            let mut seen = HashSet::new();
            for game in 1..=5 {
                new_deck(&mut seen);
                assert_eq!(seen.len(), game * 6, "soal berulang di pertandingan {game}");
            }
            // Bank soal boleh habis, tapi pertandingan tetap harus bisa dibuat.
            for _ in 0..30 {
                assert_eq!(new_deck(&mut seen).len(), 6);
            }
        }
    }

    #[test]
    fn some_rounds_are_puzzles_but_never_all() {
        for _ in 0..100 {
            let fill = new_fill_rounds(6);
            assert!((2..=4).contains(&fill.iter().filter(|f| **f).count()));
        }
    }
}
