mod judge;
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
use questions::{DATABASES, Pick};

const BREAK_TIME: Duration = Duration::from_secs(10);
const RECONNECT_TIME: Duration = Duration::from_secs(30);
const SUBMIT_GAP: Duration = Duration::from_millis(500);
/// Satu pertandingan berisi satu soal acak dari setiap level.
const LEVELS: u8 = 6;
const MIN_PLAYERS: usize = 2;
const MAX_PLAYERS: usize = 5;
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
    Submit { sql: String },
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
    /// None selama koneksi terputus.
    tx: Option<Tx>,
}

struct RoundResult {
    winner: Option<String>,
    sql: Option<String>,
}

struct Room {
    code: String,
    players: Vec<Player>,
    status: Status,
    deck: Vec<Pick>,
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

    fn broadcast(&self) {
        let question = (self.status != Status::Lobby).then(|| &VIEWS[&self.deck[self.round]]);
        // Jawaban hanya dikirim setelah ronde selesai.
        let result = self.result.as_ref().map(|r| {
            json!({
                "winner": r.winner, "sql": r.sql,
                "answer": self.deck[self.round].question().answer,
            })
        });
        let players: Vec<_> = self
            .players
            .iter()
            .map(|p| json!({ "name": p.name, "score": p.score, "attempts": p.attempts, "online": p.tx.is_some() }))
            .collect();
        for (i, p) in self.players.iter().enumerate() {
            send(p.tx.as_ref(), json!({
                "type": "state", "code": self.code, "you": i, "status": self.status.name(),
                "maxPlayers": MAX_PLAYERS, "round": self.round + 1, "rounds": self.deck.len(), "players": players,
                "question": question, "result": result, "phase": self.phase,
                "remainingMs": self.deadline.saturating_duration_since(Instant::now()).as_millis() as u64,
            }));
        }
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
            Status::Playing => end_round(&app, room, None, None),
            Status::Break if room.round + 1 < room.deck.len() => {
                room.round += 1;
                start_round(&app, room);
            }
            Status::Break => {
                room.enter(Status::Finished, Duration::ZERO);
                room.broadcast();
            }
            _ => {}
        }
    });
}

fn start_round(app: &Shared, room: &mut Room) {
    room.result = None;
    room.players.iter_mut().for_each(|p| p.attempts = 0);
    let time = round_time(room.deck[room.round].question().level);
    enter_phase(app, room, Status::Playing, time);
}

fn end_round(app: &Shared, room: &mut Room, winner: Option<String>, sql: Option<String>) {
    room.result = Some(RoundResult { winner, sql });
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
    room.players.push(Player { token: token.clone(), name, score: 0, attempts: 0, tx: Some(tx.clone()) });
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
    room.round = 0;
    room.players.iter_mut().for_each(|p| p.score = 0);
    start_round(app, room);
    Ok(())
}

async fn submit(app: &Shared, seat: &Seat, sql: String, tx: &Tx) {
    let (phase, question) = {
        let rooms = app.rooms();
        let Some(room) = rooms.get(&seat.code).filter(|r| r.status == Status::Playing) else { return };
        (room.phase, room.deck[room.round])
    };
    let verdict = {
        let _permit = app.judges.acquire().await;
        let sql = sql.clone();
        tokio::task::spawn_blocking(move || judge(question, &sql)).await
    };
    let Ok(verdict) = verdict else { return error(tx, "Checking failed, try again.") };

    let mut rooms = app.rooms();
    let Some(room) = rooms.get_mut(&seat.code).filter(|r| r.phase == phase) else { return };
    let Some(player) = room.players.iter_mut().find(|p| p.token == seat.token) else { return };
    player.attempts += 1;
    send(Some(tx), json!({ "type": "verdict", "verdict": verdict }));
    if verdict.correct {
        player.score += 1;
        let name = player.name.clone();
        end_round(app, room, Some(name), Some(sql));
    } else {
        room.broadcast();
    }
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
    if room.players.len() < MIN_PLAYERS {
        room.enter(Status::Lobby, Duration::ZERO);
        room.result = None;
        room.players.iter_mut().for_each(|p| p.score = 0);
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
}
