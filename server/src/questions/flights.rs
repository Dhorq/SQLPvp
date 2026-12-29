use super::{Database, Question};

pub const DB: Database = Database {
    name: "Flights",
    tables: &["airports", "planes", "flights", "bookings"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Leaving Indonesia",
            prompt: "List the ids of flights that leave from 'CGK' or 'DPS' on or after 2026-06-02.",
            level: 1,
            ordered: false,
            answer: "SELECT id FROM flights WHERE origin IN ('CGK', 'DPS') AND departs_on >= '2026-06-02'",
        },
        Question {
            title: "Booking totals",
            prompt: "Show the number of bookings, the total paid, and the average paid, in one row.",
            level: 1,
            ordered: false,
            answer: "SELECT COUNT(*), SUM(paid), AVG(paid) FROM bookings",
        },
        Question {
            title: "Departures",
            prompt: "Show each origin airport code and how many flights leave from it.",
            level: 2,
            ordered: false,
            answer: "SELECT origin, COUNT(*) FROM flights GROUP BY origin",
        },
        Question {
            title: "Price range",
            prompt: "Show each origin airport code with its cheapest and most expensive flight price.",
            level: 2,
            ordered: false,
            answer: "SELECT origin, MIN(price), MAX(price) FROM flights GROUP BY origin",
        },
        Question {
            title: "Domestic routes",
            prompt: "Show the flight id, origin city, and destination city of every flight that stays within one country.",
            level: 3,
            ordered: false,
            answer: "SELECT f.id, o.city, d.city FROM flights f JOIN airports o ON o.code = f.origin JOIN airports d ON d.code = f.destination WHERE o.country = d.country",
        },
        Question {
            title: "Parked planes",
            prompt: "List the models of planes that are not used on any flight.",
            level: 3,
            ordered: false,
            answer: "SELECT model FROM planes WHERE id NOT IN (SELECT plane_id FROM flights)",
        },
        Question {
            title: "Flight revenue",
            prompt: "Show each flight id and the total paid by its passengers, highest total first. Break ties by lowest id. Leave out flights with no bookings.",
            level: 4,
            ordered: true,
            answer: "SELECT flight_id, SUM(paid) AS total FROM bookings GROUP BY flight_id ORDER BY total DESC, flight_id",
        },
        Question {
            title: "Globetrotters",
            prompt: "Show each passenger and how many different countries they have flown to, but only passengers with at least 2 countries.",
            level: 4,
            ordered: false,
            answer: "SELECT b.passenger, COUNT(DISTINCT a.country) FROM bookings b JOIN flights f ON f.id = b.flight_id JOIN airports a ON a.code = f.destination GROUP BY b.passenger HAVING COUNT(DISTINCT a.country) >= 2",
        },
        Question {
            title: "Connections",
            prompt: "Find one-stop trips. Show the first flight id and second flight id where the second leaves from where the first lands, 1 to 3 days later, and does not return to the starting airport.",
            level: 5,
            ordered: false,
            answer: "SELECT a.id, b.id FROM flights a JOIN flights b ON b.origin = a.destination WHERE julianday(b.departs_on) - julianday(a.departs_on) BETWEEN 1 AND 3 AND b.destination <> a.origin",
        },
        Question {
            title: "Pricey departures",
            prompt: "Show the id, origin, and price of every flight that costs more than the average price of flights from the same origin.",
            level: 5,
            ordered: false,
            answer: "SELECT f.id, f.origin, f.price FROM flights f WHERE f.price > (SELECT AVG(x.price) FROM flights x WHERE x.origin = f.origin)",
        },
        Question {
            title: "Cheapest way there",
            prompt: "Starting from 'CGK' and taking at most 2 flights, show each airport code you can reach and the cheapest total price to get there. Ignore dates and leave out 'CGK' itself.",
            level: 6,
            ordered: false,
            answer: "WITH trips AS (SELECT destination, price FROM flights WHERE origin = 'CGK' UNION ALL SELECT b.destination, a.price + b.price FROM flights a JOIN flights b ON b.origin = a.destination WHERE a.origin = 'CGK') SELECT destination, MIN(price) FROM trips WHERE destination <> 'CGK' GROUP BY destination",
        },
        Question {
            title: "Broken itineraries",
            prompt: "Order the flights of each passenger by date, then by flight id. Show the passenger, flight id, and next flight id wherever the next flight does not leave from the airport where the previous one landed.",
            level: 6,
            ordered: false,
            answer: "SELECT passenger, id, next_id FROM (SELECT b.passenger, f.id, f.destination, LEAD(f.id) OVER w AS next_id, LEAD(f.origin) OVER w AS next_origin FROM bookings b JOIN flights f ON f.id = b.flight_id WINDOW w AS (PARTITION BY b.passenger ORDER BY f.departs_on, f.id)) WHERE next_origin <> destination",
        },
    ],
};

const SEED: &str = "
CREATE TABLE airports (code TEXT PRIMARY KEY, city TEXT NOT NULL, country TEXT NOT NULL);
CREATE TABLE planes (id INTEGER PRIMARY KEY, model TEXT NOT NULL, seats INTEGER NOT NULL);
CREATE TABLE flights (id INTEGER PRIMARY KEY, origin TEXT NOT NULL, destination TEXT NOT NULL, plane_id INTEGER NOT NULL, departs_on TEXT NOT NULL, price INTEGER NOT NULL);
CREATE TABLE bookings (flight_id INTEGER NOT NULL, passenger TEXT NOT NULL, paid INTEGER NOT NULL);
INSERT INTO airports VALUES ('CGK','Jakarta','Indonesia'),('DPS','Denpasar','Indonesia'),('SIN','Singapore','Singapore'),('KUL','Kuala Lumpur','Malaysia'),('NRT','Tokyo','Japan');
INSERT INTO planes VALUES (1,'A320',180),(2,'B777',350),(3,'ATR 72',70),(4,'A350',325),(5,'B737',189);
INSERT INTO flights VALUES
 (1,'CGK','DPS',1,'2026-06-01',900),(2,'CGK','SIN',5,'2026-06-01',1300),(3,'SIN','NRT',2,'2026-06-02',5200),(4,'DPS','CGK',1,'2026-06-03',850),
 (5,'CGK','NRT',2,'2026-06-04',6400),(6,'KUL','CGK',5,'2026-06-04',1100),(7,'SIN','KUL',3,'2026-06-05',600),(8,'DPS','SIN',1,'2026-06-05',1700);
INSERT INTO bookings VALUES
 (1,'Ratna',900),(1,'Surya',850),(2,'Ratna',1300),(2,'Tari',1250),(3,'Ratna',5200),(4,'Surya',850),(5,'Umi',6400),(5,'Wawan',6100),
 (6,'Tari',1100),(8,'Surya',1700),(8,'Umi',1600);
";

const HIDDEN: &str = "
INSERT INTO airports VALUES ('SUB','Surabaya','Indonesia'),('KIX','Osaka','Japan');
INSERT INTO planes VALUES (6,'A380',500),(7,'E190',100);
INSERT INTO flights VALUES (9,'SUB','DPS',3,'2026-06-06',550),(10,'NRT','KIX',5,'2026-06-07',1500),(11,'SUB','CGK',1,'2026-06-08',750),(12,'DPS','NRT',4,'2026-06-07',5900);
INSERT INTO bookings VALUES (9,'Wawan',550),(9,'Tari',500),(10,'Umi',1500),(11,'Wawan',750),(12,'Ratna',5900);
";
