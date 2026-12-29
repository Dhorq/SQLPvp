use super::{Database, Question};

pub const DB: Database = Database {
    name: "School",
    tables: &["students", "teachers", "courses", "enrollments"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Bogor juniors",
            prompt: "List the names of students from Bogor who are below grade 12.",
            level: 1,
            ordered: false,
            answer: "SELECT name FROM students WHERE city = 'Bogor' AND grade < 12",
        },
        Question {
            title: "Score spread",
            prompt: "Show the lowest, highest, and average score across all enrollments, in one row.",
            level: 1,
            ordered: false,
            answer: "SELECT MIN(score), MAX(score), AVG(score) FROM enrollments",
        },
        Question {
            title: "Students per grade",
            prompt: "Show each grade and how many students are in it.",
            level: 2,
            ordered: false,
            answer: "SELECT grade, COUNT(*) FROM students GROUP BY grade",
        },
        Question {
            title: "Missing scores",
            prompt: "Show the student id and course id of every enrollment that has no score yet.",
            level: 2,
            ordered: false,
            answer: "SELECT student_id, course_id FROM enrollments WHERE score IS NULL",
        },
        Question {
            title: "Busy students",
            prompt: "Show the name and number of courses of each student who takes at least 3 courses.",
            level: 3,
            ordered: false,
            answer: "SELECT s.name, COUNT(*) FROM students s JOIN enrollments e ON e.student_id = s.id GROUP BY s.id HAVING COUNT(*) >= 3",
        },
        Question {
            title: "Free teachers",
            prompt: "List the names of teachers who do not teach any course.",
            level: 3,
            ordered: false,
            answer: "SELECT name FROM teachers WHERE id NOT IN (SELECT teacher_id FROM courses)",
        },
        Question {
            title: "Course averages",
            prompt: "Show each course title and its average score, highest average first. Ignore missing scores. Break ties by title.",
            level: 4,
            ordered: true,
            answer: "SELECT c.title, AVG(e.score) AS average FROM courses c JOIN enrollments e ON e.course_id = c.id GROUP BY c.id ORDER BY average DESC, c.title",
        },
        Question {
            title: "Teacher reach",
            prompt: "Show each teacher name and how many different students they teach. Leave out teachers with no students.",
            level: 4,
            ordered: false,
            answer: "SELECT t.name, COUNT(DISTINCT e.student_id) FROM teachers t JOIN courses c ON c.teacher_id = t.id JOIN enrollments e ON e.course_id = c.id GROUP BY t.id",
        },
        Question {
            title: "Above the class",
            prompt: "Show the student name, course title, and score of every enrollment that scored above the average of its own course.",
            level: 5,
            ordered: false,
            answer: "SELECT s.name, c.title, e.score FROM enrollments e JOIN students s ON s.id = e.student_id JOIN courses c ON c.id = e.course_id WHERE e.score > (SELECT AVG(x.score) FROM enrollments x WHERE x.course_id = e.course_id)",
        },
        Question {
            title: "Top of the course",
            prompt: "For each course, show the course title, student name, and score of the highest score. If several students share it, show them all.",
            level: 5,
            ordered: false,
            answer: "SELECT title, name, score FROM (SELECT c.title, s.name, e.score, RANK() OVER (PARTITION BY c.id ORDER BY e.score DESC) AS r FROM enrollments e JOIN students s ON s.id = e.student_id JOIN courses c ON c.id = e.course_id WHERE e.score IS NOT NULL) WHERE r = 1",
        },
        Question {
            title: "Runner-up",
            prompt: "For each course, show the course title, student name, and score of the second highest distinct score. If several students share it, show them all. Leave out courses without a second score.",
            level: 6,
            ordered: false,
            answer: "SELECT title, name, score FROM (SELECT c.title, s.name, e.score, DENSE_RANK() OVER (PARTITION BY c.id ORDER BY e.score DESC) AS r FROM enrollments e JOIN students s ON s.id = e.student_id JOIN courses c ON c.id = e.course_id WHERE e.score IS NOT NULL) WHERE r = 2",
        },
        Question {
            title: "Best of each grade",
            prompt: "For each grade, show the grade, student name, and average score of the student with the highest average. Ignore missing scores. If students tie, show them all.",
            level: 6,
            ordered: false,
            answer: "SELECT grade, name, average FROM (SELECT s.grade, s.name, AVG(e.score) AS average, RANK() OVER (PARTITION BY s.grade ORDER BY AVG(e.score) DESC) AS r FROM students s JOIN enrollments e ON e.student_id = s.id WHERE e.score IS NOT NULL GROUP BY s.id) WHERE r = 1",
        },
    ],
};

const SEED: &str = "
CREATE TABLE students (id INTEGER PRIMARY KEY, name TEXT NOT NULL, grade INTEGER NOT NULL, city TEXT NOT NULL);
CREATE TABLE teachers (id INTEGER PRIMARY KEY, name TEXT NOT NULL, subject TEXT NOT NULL);
CREATE TABLE courses (id INTEGER PRIMARY KEY, title TEXT NOT NULL, teacher_id INTEGER NOT NULL, credits INTEGER NOT NULL);
CREATE TABLE enrollments (student_id INTEGER NOT NULL, course_id INTEGER NOT NULL, score INTEGER);
INSERT INTO students VALUES
 (1,'Nadia',12,'Bogor'),(2,'Oscar',10,'Depok'),(3,'Putra',11,'Bogor'),(4,'Qori',12,'Bekasi'),
 (5,'Raka',10,'Bogor'),(6,'Sinta',11,'Depok'),(7,'Tono',12,'Depok');
INSERT INTO teachers VALUES
 (1,'Mrs. Lestari','Math'),(2,'Mr. Harun','Science'),(3,'Ms. Wulan','Art'),(4,'Mr. Yusuf','History');
INSERT INTO courses VALUES
 (1,'Algebra',1,4),(2,'Statistics',1,3),(3,'Physics',2,4),(4,'Biology',2,3),(5,'Painting',3,2);
INSERT INTO enrollments VALUES
 (1,1,88),(1,3,92),(1,5,75),(2,1,64),(2,4,71),(3,1,95),(3,2,80),(3,3,58),(3,5,90),
 (4,2,85),(4,3,NULL),(5,4,83),(5,5,NULL),(6,2,66),(6,4,90),(6,1,79);
";

const HIDDEN: &str = "
INSERT INTO students VALUES (8,'Umar',12,'Bekasi'),(9,'Vina',10,'Bogor');
INSERT INTO teachers VALUES (5,'Mrs. Zahra','Music');
INSERT INTO courses VALUES (6,'World History',4,2),(7,'Robotics',2,5);
INSERT INTO enrollments VALUES (8,6,77),(8,7,94),(8,1,91),(9,7,68),(9,2,NULL),(7,6,82),(7,4,55);
";
