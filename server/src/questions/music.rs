use super::{Database, Question};

pub const DB: Database = Database {
    name: "Music",
    tables: &["artists", "songs", "listeners", "plays"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Short and recent",
            prompt: "Show the title and length in seconds of songs released in 2022 or later that are shorter than 240 seconds, shortest first.",
            level: 1,
            ordered: true,
            answer: "SELECT title, seconds FROM songs WHERE released >= 2022 AND seconds < 240 ORDER BY seconds",
        },
        Question {
            title: "Songs on rotation",
            prompt: "Show how many different songs have been played at least once.",
            level: 1,
            ordered: false,
            answer: "SELECT COUNT(DISTINCT song_id) FROM plays",
        },
        Question {
            title: "Songs per year",
            prompt: "Show each release year and how many songs came out that year.",
            level: 2,
            ordered: false,
            answer: "SELECT released, COUNT(*) FROM songs GROUP BY released",
        },
        Question {
            title: "Fresh releases",
            prompt: "Show the title and release year of the 3 newest songs, newest first. Break ties by title.",
            level: 2,
            ordered: true,
            answer: "SELECT title, released FROM songs ORDER BY released DESC, title LIMIT 3",
        },
        Question {
            title: "Never played",
            prompt: "List the titles of songs that nobody has played.",
            level: 3,
            ordered: false,
            answer: "SELECT title FROM songs WHERE id NOT IN (SELECT song_id FROM plays)",
        },
        Question {
            title: "Big catalogs",
            prompt: "Show the name and song count of each artist with at least 2 songs.",
            level: 3,
            ordered: false,
            answer: "SELECT a.name, COUNT(*) FROM artists a JOIN songs s ON s.artist_id = a.id GROUP BY a.id HAVING COUNT(*) >= 2",
        },
        Question {
            title: "Artist chart",
            prompt: "Show each artist name and total number of plays, most played first. Break ties by artist name. Leave out artists with no plays.",
            level: 4,
            ordered: true,
            answer: "SELECT a.name, COUNT(*) AS total FROM artists a JOIN songs s ON s.artist_id = a.id JOIN plays p ON p.song_id = s.id GROUP BY a.id ORDER BY total DESC, a.name",
        },
        Question {
            title: "Listening time",
            prompt: "Show the name and total seconds listened of each listener on the 'premium' plan. Every play counts as the full song.",
            level: 4,
            ordered: false,
            answer: "SELECT l.name, SUM(s.seconds) FROM listeners l JOIN plays p ON p.listener_id = l.id JOIN songs s ON s.id = p.song_id WHERE l.plan = 'premium' GROUP BY l.id",
        },
        Question {
            title: "Favorite artist",
            prompt: "For each listener, show the listener name, the name of the artist they played most, and that number of plays. If artists tie, show them all.",
            level: 5,
            ordered: false,
            answer: "SELECT listener, artist, total FROM (SELECT l.name AS listener, a.name AS artist, COUNT(*) AS total, RANK() OVER (PARTITION BY l.id ORDER BY COUNT(*) DESC) AS r FROM plays p JOIN listeners l ON l.id = p.listener_id JOIN songs s ON s.id = p.song_id JOIN artists a ON a.id = s.artist_id GROUP BY l.id, a.id) WHERE r = 1",
        },
        Question {
            title: "Plays by country",
            prompt: "Show each artist country and its share of all plays as a percentage from 0 to 100, rounded to 1 decimal. Leave out countries with no plays.",
            level: 5,
            ordered: false,
            answer: "SELECT a.country, ROUND(100.0 * COUNT(*) / (SELECT COUNT(*) FROM plays), 1) FROM plays p JOIN songs s ON s.id = p.song_id JOIN artists a ON a.id = s.artist_id GROUP BY a.country",
        },
        Question {
            title: "Listening streaks",
            prompt: "For each listener, show the name and the length of their longest run of consecutive days with at least one play.",
            level: 6,
            ordered: false,
            answer: "WITH d AS (SELECT DISTINCT listener_id, julianday(played_on) AS day FROM plays), g AS (SELECT listener_id, day - ROW_NUMBER() OVER (PARTITION BY listener_id ORDER BY day) AS island FROM d), r AS (SELECT listener_id, COUNT(*) AS days FROM g GROUP BY listener_id, island) SELECT l.name, MAX(r.days) FROM r JOIN listeners l ON l.id = r.listener_id GROUP BY l.id",
        },
        Question {
            title: "Completionists",
            prompt: "Show the listener name and artist name for every listener who has played all songs by that artist.",
            level: 6,
            ordered: false,
            answer: "SELECT l.name, a.name FROM listeners l JOIN plays p ON p.listener_id = l.id JOIN songs s ON s.id = p.song_id JOIN artists a ON a.id = s.artist_id GROUP BY l.id, a.id HAVING COUNT(DISTINCT s.id) = (SELECT COUNT(*) FROM songs x WHERE x.artist_id = a.id)",
        },
    ],
};

const SEED: &str = "
CREATE TABLE artists (id INTEGER PRIMARY KEY, name TEXT NOT NULL, country TEXT NOT NULL);
CREATE TABLE songs (id INTEGER PRIMARY KEY, title TEXT NOT NULL, artist_id INTEGER NOT NULL, seconds INTEGER NOT NULL, released INTEGER NOT NULL);
CREATE TABLE listeners (id INTEGER PRIMARY KEY, name TEXT NOT NULL, plan TEXT NOT NULL);
CREATE TABLE plays (listener_id INTEGER NOT NULL, song_id INTEGER NOT NULL, played_on TEXT NOT NULL);
INSERT INTO artists VALUES
 (1,'Senja Band','Indonesia'),(2,'Northern Line','England'),(3,'Kumo','Japan'),(4,'Lampu Kota','Indonesia');
INSERT INTO songs VALUES
 (1,'Paper Boats',1,251,2021),(2,'Last Train Home',2,198,2019),(3,'Quiet Rain',3,305,2023),(4,'Neon Street',4,224,2023),
 (5,'Second Coffee',1,187,2024),(6,'Platform Nine',2,262,2021),(7,'Snow Letters',3,176,2019),(8,'Rooftop',1,240,2022);
INSERT INTO listeners VALUES (1,'Aldi','premium'),(2,'Bunga','free'),(3,'Candra','premium'),(4,'Dinda','free');
INSERT INTO plays VALUES
 (1,1,'2026-05-01'),(1,1,'2026-05-02'),(1,3,'2026-05-02'),(1,5,'2026-05-04'),(2,2,'2026-05-01'),(2,6,'2026-05-03'),
 (2,4,'2026-05-03'),(3,3,'2026-05-02'),(3,3,'2026-05-05'),(3,1,'2026-05-05'),(4,4,'2026-05-06'),(4,1,'2026-05-06'),(4,4,'2026-05-07');
";

const HIDDEN: &str = "
INSERT INTO artists VALUES (5,'Harbor Lights','England'),(6,'Mika Sol','Spain');
INSERT INTO songs VALUES (9,'Tidal',5,333,2025),(10,'Sol Y Sal',6,211,2025),(11,'Anchor',5,190,2024);
INSERT INTO listeners VALUES (5,'Erlan','free'),(6,'Fitri','premium');
INSERT INTO plays VALUES (5,9,'2026-05-08'),(5,9,'2026-05-09'),(5,10,'2026-05-09'),(6,2,'2026-05-10'),(6,6,'2026-05-10'),(6,8,'2026-05-11'),(1,10,'2026-05-12');
";
