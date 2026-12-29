//! Mengubah query jawaban menjadi soal isian.

use rand::RngExt;
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum Part {
    Text(String),
    Blank(usize),
}

pub struct Template {
    pub parts: Vec<Part>,
    /// Jumlah kata di setiap bagian kosong, sebagai petunjuk.
    pub words: Vec<usize>,
}

impl Template {
    pub fn fill(&self, values: &[String]) -> String {
        self.parts
            .iter()
            .map(|p| match p {
                Part::Text(t) => t.as_str(),
                Part::Blank(i) => values[*i].as_str(),
            })
            .collect()
    }
}

#[derive(Debug)]
struct Token<'a> {
    /// Spasi atau baris baru sebelum token.
    gap: String,
    text: &'a str,
}

impl Token<'_> {
    fn is_word(&self) -> bool {
        self.text.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '\'')
    }
}

fn tokenize(sql: &str) -> Vec<Token<'_>> {
    const CLAUSES: [&str; 8] = ["FROM", "JOIN", "WHERE", "GROUP", "HAVING", "ORDER", "LIMIT", "UNION"];
    let bytes = sql.as_bytes();
    let mut tokens: Vec<Token> = Vec::new();
    // Untuk setiap kurung yang terbuka: apakah isinya subquery.
    let mut nested: Vec<bool> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let spaced = bytes[i] == b' ';
        if spaced {
            i += 1;
            continue;
        }
        let start = i;
        match bytes[i] {
            b'\'' => {
                i += 1;
                while bytes[i] != b'\'' {
                    i += 1;
                }
                i += 1;
            }
            c if c.is_ascii_alphanumeric() || c == b'_' => {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'.')) {
                    i += 1;
                }
            }
            b'<' | b'>' => {
                i += 1;
                if i < bytes.len() && matches!(bytes[i], b'=' | b'>') {
                    i += 1;
                }
            }
            _ => i += 1,
        }
        let text = &sql[start..i];
        if tokens.last().is_some_and(|t| t.text == "(") {
            *nested.last_mut().unwrap() = matches!(text, "SELECT" | "WITH");
        }
        let gap = if start == 0 || bytes[start - 1] != b' ' {
            String::new()
        } else if CLAUSES.contains(&text) && *nested.last().unwrap_or(&true) {
            format!("\n{}", "  ".repeat(nested.len()))
        } else {
            " ".into()
        };
        match text {
            "(" => nested.push(false),
            ")" => {
                nested.pop();
            }
            _ => {}
        }
        tokens.push(Token { gap, text });
    }
    tokens
}

/// Bagian yang enak dikosongkan: diawali kata, kurungnya seimbang, dan tidak berakhir menggantung.
fn is_good(span: &[Token]) -> bool {
    let (first, last) = (&span[0], &span[span.len() - 1]);
    if !first.is_word() || !(last.is_word() || last.text == ")") {
        return false;
    }
    // Alias satu huruf atau AS sendirian lebih mirip tebak-tebakan.
    if span.len() == 1 && (first.text == "AS" || (first.text.len() == 1 && !first.text.as_bytes()[0].is_ascii_digit())) {
        return false;
    }
    let mut depth = 0;
    span.iter().all(|t| {
        depth += match t.text {
            "(" => 1,
            ")" => -1,
            _ => 0,
        };
        depth >= 0
    }) && depth == 0
}

fn pick_spans(tokens: &[Token], count: usize, rng: &mut impl RngExt) -> Option<Vec<(usize, usize)>> {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for _ in 0..count {
        // Kadang satu kata, kadang potongan query yang agak panjang.
        let wanted = match rng.random_range(0..10) {
            0..4 => 1,
            4..7 => rng.random_range(2..=3),
            _ => rng.random_range(4..=8),
        };
        let span = (1..=wanted).rev().find_map(|len| {
            // Token pertama (SELECT atau WITH) selalu ditampilkan.
            let options: Vec<usize> = (1..(tokens.len() + 1).saturating_sub(len))
                .filter(|&s| is_good(&tokens[s..s + len]) && spans.iter().all(|&(a, b)| s > b || s + len < a))
                .collect();
            (!options.is_empty()).then(|| {
                let start = options[rng.random_range(0..options.len())];
                (start, start + len)
            })
        })?;
        spans.push(span);
    }
    spans.sort();
    Some(spans)
}

/// Membuat `count` bagian kosong, atau kurang kalau querynya terlalu pendek.
pub fn make(sql: &str, count: usize, rng: &mut impl RngExt) -> Template {
    let tokens = tokenize(sql);
    let spans = (1..=count)
        .rev()
        .find_map(|n| (0..50).find_map(|_| pick_spans(&tokens, n, rng)))
        .expect("setiap query punya bagian yang bisa dikosongkan");

    let mut parts = Vec::new();
    let mut words = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < tokens.len() {
        text.push_str(&tokens[i].gap);
        if let Some(&(start, end)) = spans.iter().find(|s| s.0 == i) {
            parts.push(Part::Text(std::mem::take(&mut text)));
            parts.push(Part::Blank(words.len()));
            words.push(tokens[start..end].iter().filter(|t| t.is_word()).count());
            i = end;
        } else {
            text.push_str(tokens[i].text);
            i += 1;
        }
    }
    parts.push(Part::Text(text));
    Template { parts, words }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{judge::judge, questions::Pick};

    fn squash(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn layout_does_not_change_any_answer() {
        for p in Pick::all() {
            let sql = p.question().answer;
            let shown: String = tokenize(sql).iter().map(|t| format!("{}{}", t.gap, t.text)).collect();
            assert_eq!(squash(&shown), sql);
            assert!(judge(p, &shown).correct, "{}", p.question().title);
        }
    }

    #[test]
    fn every_question_can_have_three_blanks() {
        let mut rng = rand::rng();
        let mut lengths = std::collections::HashSet::<usize>::new();
        for p in Pick::all() {
            let sql = p.question().answer;
            for _ in 0..30 {
                let t = make(sql, 3, &mut rng);
                assert_eq!(t.words.len(), 3, "{}", p.question().title);
                lengths.extend(&t.words);
                // Potongan yang terlihat harus muncul berurutan di jawaban aslinya.
                let full = squash(sql);
                let mut rest = full.as_str();
                for part in &t.parts {
                    if let Part::Text(text) = part {
                        let text = squash(text);
                        let at = rest.find(&text).expect("teks template ada di jawaban");
                        rest = &rest[at + text.len()..];
                    }
                }
            }
        }
        assert!(lengths.contains(&1) && lengths.iter().any(|&w| w >= 4), "{lengths:?}");
    }

    #[test]
    fn fill_puts_values_back() {
        let t = make("SELECT name FROM products WHERE stock = 0", 2, &mut rand::rng());
        let sql = t.fill(&["AAA".into(), "BBB".into()]);
        assert!(sql.starts_with("SELECT") && sql.find("AAA") < sql.find("BBB"));
    }
}
