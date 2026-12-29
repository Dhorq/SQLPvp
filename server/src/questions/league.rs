use super::{Database, Question};

pub const DB: Database = Database {
    name: "Football league",
    tables: &["teams", "players", "matches"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Young attack",
            prompt: "Show the name and age of players under 25 whose position is 'FW' or 'MF', youngest first. Break ties by name.",
            level: 1,
            ordered: true,
            answer: "SELECT name, age FROM players WHERE age < 25 AND position IN ('FW', 'MF') ORDER BY age, name",
        },
        Question {
            title: "Away thrashings",
            prompt: "List the ids of matches the away team won by at least 2 goals.",
            level: 1,
            ordered: false,
            answer: "SELECT id FROM matches WHERE away_goals - home_goals >= 2",
        },
        Question {
            title: "Age by position",
            prompt: "Show each position and the average age of its players.",
            level: 2,
            ordered: false,
            answer: "SELECT position, AVG(age) FROM players GROUP BY position",
        },
        Question {
            title: "Goal fests",
            prompt: "Show the match id and total goals of every match with at least 4 goals in total.",
            level: 2,
            ordered: false,
            answer: "SELECT id, home_goals + away_goals FROM matches WHERE home_goals + away_goals >= 4",
        },
        Question {
            title: "Home wins",
            prompt: "Show each team name and its number of home wins. Leave out teams with none.",
            level: 3,
            ordered: false,
            answer: "SELECT t.name, COUNT(*) FROM teams t JOIN matches m ON m.home_id = t.id WHERE m.home_goals > m.away_goals GROUP BY t.id",
        },
        Question {
            title: "Experienced squads",
            prompt: "Show the name and average player age of each team whose average age is above 27.",
            level: 3,
            ordered: false,
            answer: "SELECT t.name, AVG(p.age) FROM teams t JOIN players p ON p.team_id = t.id GROUP BY t.id HAVING AVG(p.age) > 27",
        },
        Question {
            title: "Goals scored",
            prompt: "Show each team name and its total goals scored, home and away combined, highest first. Break ties by team name.",
            level: 4,
            ordered: true,
            answer: "SELECT t.name, SUM(CASE WHEN m.home_id = t.id THEN m.home_goals ELSE m.away_goals END) AS goals FROM teams t JOIN matches m ON t.id IN (m.home_id, m.away_id) GROUP BY t.id ORDER BY goals DESC, t.name",
        },
        Question {
            title: "Home fortress",
            prompt: "List the names of teams that have played at home and never lost there.",
            level: 4,
            ordered: false,
            answer: "SELECT t.name FROM teams t JOIN matches m ON m.home_id = t.id GROUP BY t.id HAVING SUM(m.home_goals < m.away_goals) = 0",
        },
        Question {
            title: "League table",
            prompt: "Show each team name and its points, highest first. A win is 3 points, a draw is 1. Break ties by team name.",
            level: 5,
            ordered: true,
            answer: "SELECT t.name, SUM(CASE WHEN m.home_goals = m.away_goals THEN 1 WHEN (m.home_id = t.id) = (m.home_goals > m.away_goals) THEN 3 ELSE 0 END) AS points FROM teams t JOIN matches m ON t.id IN (m.home_id, m.away_id) GROUP BY t.id ORDER BY points DESC, t.name",
        },
        Question {
            title: "Squad elders",
            prompt: "For each team, show the team name, player name, and age of its oldest player. If players tie, show them all.",
            level: 5,
            ordered: false,
            answer: "SELECT t.name, p.name, p.age FROM players p JOIN teams t ON t.id = p.team_id WHERE p.age = (SELECT MAX(x.age) FROM players x WHERE x.team_id = p.team_id)",
        },
        Question {
            title: "Full standings",
            prompt: "Show each team name, wins, draws, losses, and goal difference. Sort by points (win 3, draw 1), then goal difference, both highest first, then team name.",
            level: 6,
            ordered: true,
            answer: "WITH g AS (SELECT home_id AS team_id, home_goals AS f, away_goals AS a FROM matches UNION ALL SELECT away_id, away_goals, home_goals FROM matches) SELECT t.name, SUM(f > a), SUM(f = a), SUM(f < a), SUM(f - a) FROM g JOIN teams t ON t.id = g.team_id GROUP BY t.id ORDER BY SUM(f > a) * 3 + SUM(f = a) DESC, SUM(f - a) DESC, t.name",
        },
        Question {
            title: "Points race",
            prompt: "For every team and every match it played, show the team name, match date, and the total points it had collected up to and including that match. A win is 3 points, a draw is 1.",
            level: 6,
            ordered: false,
            answer: "WITH g AS (SELECT home_id AS team_id, played_on, home_goals AS f, away_goals AS a FROM matches UNION ALL SELECT away_id, played_on, away_goals, home_goals FROM matches) SELECT t.name, g.played_on, SUM(CASE WHEN f > a THEN 3 WHEN f = a THEN 1 ELSE 0 END) OVER (PARTITION BY t.id ORDER BY g.played_on) FROM g JOIN teams t ON t.id = g.team_id",
        },
    ],
};

const SEED: &str = "
CREATE TABLE teams (id INTEGER PRIMARY KEY, name TEXT NOT NULL, city TEXT NOT NULL, founded INTEGER NOT NULL);
CREATE TABLE players (id INTEGER PRIMARY KEY, name TEXT NOT NULL, team_id INTEGER NOT NULL, position TEXT NOT NULL, age INTEGER NOT NULL);
CREATE TABLE matches (id INTEGER PRIMARY KEY, home_id INTEGER NOT NULL, away_id INTEGER NOT NULL, home_goals INTEGER NOT NULL, away_goals INTEGER NOT NULL, played_on TEXT NOT NULL);
INSERT INTO teams VALUES (1,'Garuda FC','Jakarta',1932),(2,'Harbor United','Surabaya',1951),(3,'Red Volcano','Yogyakarta',1947),(4,'Island Stars','Denpasar',1988);
INSERT INTO players VALUES
 (1,'Arif',1,'GK',31),(2,'Bagus',1,'FW',24),(3,'Cahyo',1,'DF',29),(4,'Dimas',2,'GK',27),(5,'Endra',2,'FW',22),(6,'Fikri',2,'MF',26),
 (7,'Gilang',3,'FW',33),(8,'Hadi',3,'DF',30),(9,'Ivan',3,'MF',28),(10,'Jefri',4,'GK',20),(11,'Kevin',4,'FW',23),(12,'Lukman',4,'DF',23);
INSERT INTO matches VALUES
 (1,1,2,2,1,'2026-02-01'),(2,3,4,0,0,'2026-02-01'),(3,2,3,3,2,'2026-02-08'),(4,4,1,1,4,'2026-02-08'),
 (5,1,3,1,1,'2026-02-15'),(6,2,4,2,0,'2026-02-15'),(7,3,1,2,0,'2026-02-22'),(8,4,2,3,3,'2026-02-22');
";

const HIDDEN: &str = "
INSERT INTO teams VALUES (5,'River Hawks','Palembang',1949),(6,'Coal City','Balikpapan',1990);
INSERT INTO players VALUES (13,'Malik',5,'GK',35),(14,'Naufal',5,'MF',29),(15,'Omar',6,'FW',21),(16,'Pandu',6,'DF',34),(17,'Rizal',4,'MF',25);
INSERT INTO matches VALUES (9,5,1,2,2,'2026-03-01'),(10,5,6,4,1,'2026-03-08'),(11,6,3,0,1,'2026-03-15'),(12,1,4,0,2,'2026-03-15');
";
