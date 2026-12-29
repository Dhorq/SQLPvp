use super::{Database, Question};

pub const DB: Database = Database {
    name: "Hospital",
    tables: &["doctors", "patients", "visits", "prescriptions"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Adults in Solo",
            prompt: "Show the name and birth year of patients from Solo born before 2000, oldest first.",
            level: 1,
            ordered: true,
            answer: "SELECT name, birth_year FROM patients WHERE city = 'Solo' AND birth_year < 2000 ORDER BY birth_year",
        },
        Question {
            title: "Fee summary",
            prompt: "Show the lowest, highest, and average visit fee, in one row.",
            level: 1,
            ordered: false,
            answer: "SELECT MIN(fee), MAX(fee), AVG(fee) FROM visits",
        },
        Question {
            title: "Doctor workload",
            prompt: "Show each doctor id and how many visits they handled.",
            level: 2,
            ordered: false,
            answer: "SELECT doctor_id, COUNT(*) FROM visits GROUP BY doctor_id",
        },
        Question {
            title: "Medicine days",
            prompt: "Show each medicine and the total number of days it was prescribed for.",
            level: 2,
            ordered: false,
            answer: "SELECT medicine, SUM(days) FROM prescriptions GROUP BY medicine",
        },
        Question {
            title: "No visits yet",
            prompt: "List the names of patients who have never had a visit.",
            level: 3,
            ordered: false,
            answer: "SELECT name FROM patients WHERE id NOT IN (SELECT patient_id FROM visits)",
        },
        Question {
            title: "Regular patients",
            prompt: "Show the name and number of visits of each patient with at least 2 visits.",
            level: 3,
            ordered: false,
            answer: "SELECT p.name, COUNT(*) FROM patients p JOIN visits v ON v.patient_id = p.id GROUP BY p.id HAVING COUNT(*) >= 2",
        },
        Question {
            title: "Department income",
            prompt: "Show each department and its total visit fees, highest first. Break ties by department name. Leave out departments with no visits.",
            level: 4,
            ordered: true,
            answer: "SELECT d.department, SUM(v.fee) AS total FROM doctors d JOIN visits v ON v.doctor_id = d.id GROUP BY d.department ORDER BY total DESC, d.department",
        },
        Question {
            title: "Second opinions",
            prompt: "Show the name of each patient who has seen at least 2 different doctors, and how many doctors they saw.",
            level: 4,
            ordered: false,
            answer: "SELECT p.name, COUNT(DISTINCT v.doctor_id) FROM patients p JOIN visits v ON v.patient_id = p.id GROUP BY p.id HAVING COUNT(DISTINCT v.doctor_id) >= 2",
        },
        Question {
            title: "Latest visit",
            prompt: "For each patient with a visit, show the patient name, the date of their latest visit, and the name of the doctor they saw then.",
            level: 5,
            ordered: false,
            answer: "SELECT p.name, v.visited_on, d.name FROM visits v JOIN patients p ON p.id = v.patient_id JOIN doctors d ON d.id = v.doctor_id WHERE v.visited_on = (SELECT MAX(x.visited_on) FROM visits x WHERE x.patient_id = v.patient_id)",
        },
        Question {
            title: "Pricey visits",
            prompt: "Show the visit id, department, and fee of every visit that cost more than the average fee of its department.",
            level: 5,
            ordered: false,
            answer: "SELECT id, department, fee FROM (SELECT v.id, d.department, v.fee, AVG(v.fee) OVER (PARTITION BY d.department) AS average FROM visits v JOIN doctors d ON d.id = v.doctor_id) WHERE fee > average",
        },
        Question {
            title: "Quick returns",
            prompt: "For each patient with at least 2 visits, show the name and the smallest number of days between two visits in a row.",
            level: 6,
            ordered: false,
            answer: "SELECT p.name, MIN(g.gap) FROM (SELECT patient_id, julianday(visited_on) - julianday(LAG(visited_on) OVER (PARTITION BY patient_id ORDER BY visited_on)) AS gap FROM visits) g JOIN patients p ON p.id = g.patient_id WHERE g.gap IS NOT NULL GROUP BY p.id",
        },
        Question {
            title: "Department share",
            prompt: "For each doctor with visits, show the doctor name, department, and their share of the total fees of that department as a percentage from 0 to 100, rounded to 1 decimal.",
            level: 6,
            ordered: false,
            answer: "SELECT d.name, d.department, ROUND(100.0 * SUM(v.fee) / SUM(SUM(v.fee)) OVER (PARTITION BY d.department), 1) FROM doctors d JOIN visits v ON v.doctor_id = d.id GROUP BY d.id",
        },
    ],
};

const SEED: &str = "
CREATE TABLE doctors (id INTEGER PRIMARY KEY, name TEXT NOT NULL, department TEXT NOT NULL);
CREATE TABLE patients (id INTEGER PRIMARY KEY, name TEXT NOT NULL, birth_year INTEGER NOT NULL, city TEXT NOT NULL);
CREATE TABLE visits (id INTEGER PRIMARY KEY, patient_id INTEGER NOT NULL, doctor_id INTEGER NOT NULL, visited_on TEXT NOT NULL, fee INTEGER NOT NULL);
CREATE TABLE prescriptions (visit_id INTEGER NOT NULL, medicine TEXT NOT NULL, days INTEGER NOT NULL);
INSERT INTO doctors VALUES
 (1,'Dr. Anwar','Cardiology'),(2,'Dr. Bella','Pediatrics'),(3,'Dr. Chandra','Dermatology'),(4,'Dr. Dian','Cardiology'),(5,'Dr. Eko','Neurology');
INSERT INTO patients VALUES
 (1,'Gina',1985,'Solo'),(2,'Hendra',1972,'Semarang'),(3,'Intan',2016,'Solo'),(4,'Joni',1990,'Solo'),(5,'Kartika',2018,'Semarang'),(6,'Leo',1965,'Solo');
INSERT INTO visits VALUES
 (1,1,1,'2026-04-01',300),(2,2,1,'2026-04-01',300),(3,3,2,'2026-04-02',200),(4,4,3,'2026-04-03',250),(5,2,4,'2026-04-06',350),
 (6,5,2,'2026-04-06',200),(7,1,3,'2026-04-08',250),(8,3,2,'2026-04-10',180),(9,2,1,'2026-04-15',300);
INSERT INTO prescriptions VALUES
 (1,'Aspirin',30),(2,'Aspirin',14),(2,'Statin',30),(3,'Syrup',5),(4,'Cream',10),(5,'Statin',60),(6,'Syrup',7),(8,'Vitamin C',10),(9,'Aspirin',30);
";

const HIDDEN: &str = "
INSERT INTO doctors VALUES (6,'Dr. Farah','Pediatrics');
INSERT INTO patients VALUES (7,'Maya',1979,'Solo'),(8,'Niko',2012,'Semarang'),(9,'Olin',2001,'Solo');
INSERT INTO visits VALUES (10,7,5,'2026-04-16',400),(11,8,6,'2026-04-17',220),(12,6,4,'2026-04-18',350),(13,7,1,'2026-04-20',300);
INSERT INTO prescriptions VALUES (10,'Statin',20),(11,'Syrup',6),(13,'Aspirin',7);
";
