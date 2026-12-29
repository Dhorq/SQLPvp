//! Menjalankan SQL pemain di database SQLite sekali pakai dan menilai hasilnya.

use std::time::{Duration, Instant};

use rusqlite::{
    Connection, Error,
    hooks::{AuthAction, AuthContext, Authorization},
    limits::Limit,
    types::ValueRef,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::questions::{HIDDEN, Question, SEED, TABLES};

const TIME_LIMIT: Duration = Duration::from_secs(1);
const MAX_ROWS: usize = 500;
const MAX_BYTES: usize = 256 * 1024;
const PREVIEW_ROWS: usize = 50;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

#[derive(Serialize, Debug)]
pub struct Verdict {
    pub correct: bool,
    pub message: String,
    pub output: Option<Table>,
}

fn open(hidden: bool) -> rusqlite::Result<Connection> {
    let db = Connection::open_in_memory()?;
    // Batas heap berlaku untuk seluruh proses, jadi query rakus gagal sendiri tanpa menjatuhkan server.
    db.execute_batch("PRAGMA hard_heap_limit = 100000000; PRAGMA temp_store = MEMORY;")?;
    db.execute_batch(SEED)?;
    if hidden {
        db.execute_batch(HIDDEN)?;
    }
    Ok(db)
}

fn sandbox(db: &mut Connection) -> rusqlite::Result<()> {
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, 10_000)?;
    db.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, 5_000)?;
    db.set_limit(Limit::SQLITE_LIMIT_COLUMN, 50)?;
    db.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)?;
    db.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
        AuthAction::Select
        | AuthAction::Read { .. }
        | AuthAction::Function { .. }
        | AuthAction::Recursive => Authorization::Allow,
        _ => Authorization::Deny,
    }))?;
    let start = Instant::now();
    db.progress_handler(1000, Some(move || start.elapsed() > TIME_LIMIT))
}

fn query(db: &Connection, sql: &str) -> Result<Table, String> {
    let mut stmt = db.prepare(sql).map_err(explain)?;
    let columns: Vec<String> = stmt.column_names().map(|c| c.to_string()).collect();
    if columns.is_empty() {
        return Err("Write one SELECT query.".into());
    }
    let mut rows = stmt.query([]).map_err(explain)?;
    let mut out = Vec::new();
    let mut bytes = 0;
    while let Some(row) = rows.next().map_err(explain)? {
        let mut cells = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            cells.push(match row.get_ref(i).map_err(explain)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(n) => json!(n),
                ValueRef::Text(t) => {
                    bytes += t.len();
                    json!(String::from_utf8_lossy(t))
                }
                ValueRef::Blob(b) => json!(format!("<blob {} bytes>", b.len())),
            });
        }
        out.push(cells);
        if out.len() > MAX_ROWS || bytes > MAX_BYTES {
            return Err(format!("Result is too large (max {MAX_ROWS} rows)."));
        }
    }
    Ok(Table { columns, rows: out })
}

fn explain(e: Error) -> String {
    match &e {
        Error::MultipleStatement => return "Send only one query.".into(),
        Error::SqliteFailure(f, _) => match f.code {
            rusqlite::ErrorCode::OperationInterrupted => {
                return "Query took too long and was stopped.".into();
            }
            rusqlite::ErrorCode::AuthorizationForStatementDenied => {
                return "Only SELECT queries are allowed.".into();
            }
            _ => {}
        },
        _ => {}
    }
    match e {
        Error::SqlInputError { msg, .. } | Error::SqliteFailure(_, Some(msg)) => {
            if msg.contains("not authorized") {
                "Only SELECT queries are allowed.".into()
            } else {
                msg
            }
        }
        e => e.to_string(),
    }
}

fn run_player(hidden: bool, sql: &str) -> Result<Table, String> {
    let mut db = open(hidden).map_err(|e| e.to_string())?;
    sandbox(&mut db).map_err(|e| e.to_string())?;
    query(&db, sql)
}

fn reference(hidden: bool, sql: &str) -> Result<Table, String> {
    query(&open(hidden).map_err(|e| e.to_string())?, sql)
}

/// Hasil yang diharapkan pada data yang terlihat.
pub fn expected(q: &Question) -> Table {
    reference(false, q.answer).expect("query jawaban harus valid")
}

/// Isi semua tabel, untuk panel skema.
pub fn tables() -> Vec<Value> {
    TABLES
        .iter()
        .map(|name| {
            let t = reference(false, &format!("SELECT * FROM {name}")).expect("tabel ada");
            json!({ "name": name, "columns": t.columns, "rows": t.rows })
        })
        .collect()
}

/// Bentuk seragam: 5 dan 5.0 dianggap sama, pecahan dibandingkan sampai 2 desimal.
fn normalize(t: &Table, ordered: bool) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = t
        .rows
        .iter()
        .map(|r| {
            r.iter()
                .map(|v| match v.as_f64() {
                    Some(n) => format!("n:{n:.2}"),
                    None => v.to_string(),
                })
                .collect()
        })
        .collect();
    if !ordered {
        rows.sort();
    }
    rows
}

fn same(a: &Table, b: &Table, ordered: bool) -> bool {
    a.columns.len() == b.columns.len() && normalize(a, ordered) == normalize(b, ordered)
}

fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

pub fn judge(q: &Question, sql: &str) -> Verdict {
    let mut output = match run_player(false, sql) {
        Ok(t) => t,
        Err(message) => return Verdict { correct: false, message, output: None },
    };
    let want = expected(q);
    let message = if output.columns.len() != want.columns.len() {
        format!("Expected {}, got {}.", count(want.columns.len(), "column"), output.columns.len())
    } else if output.rows.len() != want.rows.len() {
        format!("Expected {}, got {}.", count(want.rows.len(), "row"), output.rows.len())
    } else if !same(&output, &want, q.ordered) {
        if q.ordered && same(&output, &want, false) {
            "Right rows, wrong order.".into()
        } else {
            "Right size, but the values do not match.".into()
        }
    } else {
        let passes_hidden = match (run_player(true, sql), reference(true, q.answer)) {
            (Ok(got), Ok(want)) => same(&got, &want, q.ordered),
            _ => false,
        };
        if passes_hidden {
            "Correct".into()
        } else {
            "Matches this data but fails on other data. Do not hardcode the answer.".into()
        }
    };
    output.rows.truncate(PREVIEW_ROWS);
    Verdict { correct: message == "Correct", message, output: Some(output) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::questions::QUESTIONS;

    #[test]
    fn every_answer_passes_and_hidden_data_differs() {
        for q in QUESTIONS {
            let v = judge(q, q.answer);
            assert!(v.correct, "{}: {}", q.title, v.message);
            let (a, b) = (expected(q), reference(true, q.answer).unwrap());
            assert!(!a.rows.is_empty(), "{} kosong", q.title);
            assert!(!same(&a, &b, q.ordered), "{}: data tersembunyi tidak membedakan", q.title);
        }
    }

    #[test]
    fn rejects_hardcoded_and_wrong_order() {
        let v = judge(&QUESTIONS[0], "VALUES ('Bima'),('Dewa'),('Gita')");
        assert!(!v.correct && v.message.contains("other data"), "{}", v.message);
        let v = judge(&QUESTIONS[2], "SELECT * FROM (SELECT name, price FROM products ORDER BY price DESC LIMIT 3) ORDER BY price");
        assert!(!v.correct && v.message.contains("wrong order"), "{}", v.message);
    }

    #[test]
    fn sandbox_blocks_everything_but_select() {
        for sql in [
            "DROP TABLE products",
            "DELETE FROM products",
            "INSERT INTO products VALUES (99,'x','x',1,1)",
            "CREATE TABLE x (a)",
            "ATTACH 'x.db' AS x",
            "VACUUM INTO 'x.db'",
            "PRAGMA hard_heap_limit = 0",
            "SELECT load_extension('x')",
            "SELECT 1; SELECT 2",
            "",
        ] {
            let r = run_player(false, sql);
            assert!(r.is_err(), "lolos: {sql}");
        }
    }

    #[test]
    fn stops_runaway_queries() {
        let start = Instant::now();
        let forever = "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM n) ";
        for tail in [
            "SELECT count(*) FROM n",
            "SELECT x FROM n",
            "SELECT x, hex(randomblob(4000)) h FROM n ORDER BY h",
        ] {
            assert!(run_player(false, &format!("{forever}{tail}")).is_err(), "lolos: {tail}");
        }
        assert!(run_player(false, "SELECT zeroblob(1000000000)").is_err());
        assert!(start.elapsed() < Duration::from_secs(8));
        // Server harus tetap normal setelahnya.
        assert!(judge(&QUESTIONS[0], QUESTIONS[0].answer).correct);
    }
}
