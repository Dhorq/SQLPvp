//! Bank soal. Tiap file berisi satu database beserta soalnya.

mod flights;
mod hospital;
mod league;
mod music;
mod school;
mod shop;

pub struct Question {
    pub title: &'static str,
    pub prompt: &'static str,
    /// 1 (paling mudah) sampai 6. Juga menentukan lama waktunya dalam menit.
    pub level: u8,
    /// Urutan baris ikut dinilai.
    pub ordered: bool,
    pub answer: &'static str,
}

pub struct Database {
    pub name: &'static str,
    pub tables: &'static [&'static str],
    /// Data yang dilihat pemain.
    pub seed: &'static str,
    /// Perubahan untuk data tersembunyi, supaya jawaban yang ditulis manual tidak lolos.
    pub hidden: &'static str,
    pub questions: &'static [Question],
}

/// Satu pertandingan memakai database berbeda di setiap level, jadi jumlahnya minimal sebanyak level.
pub static DATABASES: [Database; 6] =
    [shop::DB, school::DB, music::DB, league::DB, flights::DB, hospital::DB];

/// Penunjuk ke satu soal.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pick {
    pub db: usize,
    pub question: usize,
}

impl Pick {
    pub fn db(self) -> &'static Database {
        &DATABASES[self.db]
    }

    pub fn question(self) -> &'static Question {
        &self.db().questions[self.question]
    }

    pub fn all() -> impl Iterator<Item = Pick> {
        DATABASES
            .iter()
            .enumerate()
            .flat_map(|(db, d)| (0..d.questions.len()).map(move |question| Pick { db, question }))
    }
}
