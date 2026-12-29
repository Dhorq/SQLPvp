use super::{Database, Question};

pub const DB: Database = Database {
    name: "Shop",
    tables: &["customers", "products", "orders", "order_items"],
    seed: SEED,
    hidden: HIDDEN,
    questions: &[
        Question {
            title: "Affordable tech",
            prompt: "Show the name and price of 'Electronics' products under 600000, cheapest first.",
            level: 1,
            ordered: true,
            answer: "SELECT name, price FROM products WHERE category = 'Electronics' AND price < 600000 ORDER BY price",
        },
        Question {
            title: "Recent orders",
            prompt: "Show the id and order date of every 'completed' order placed on or after 2026-03-01.",
            level: 1,
            ordered: false,
            answer: "SELECT id, order_date FROM orders WHERE status = 'completed' AND order_date >= '2026-03-01'",
        },
        Question {
            title: "Top three prices",
            prompt: "Show the name and price of the 3 most expensive products, most expensive first.",
            level: 2,
            ordered: true,
            answer: "SELECT name, price FROM products ORDER BY price DESC LIMIT 3",
        },
        Question {
            title: "Status count",
            prompt: "Show each order status and how many orders have it.",
            level: 2,
            ordered: false,
            answer: "SELECT status, COUNT(*) FROM orders GROUP BY status",
        },
        Question {
            title: "Category average",
            prompt: "Show each product category and its average price.",
            level: 2,
            ordered: false,
            answer: "SELECT category, AVG(price) FROM products GROUP BY category",
        },
        Question {
            title: "Never ordered",
            prompt: "List the names of customers who have never placed an order.",
            level: 3,
            ordered: false,
            answer: "SELECT name FROM customers WHERE id NOT IN (SELECT customer_id FROM orders)",
        },
        Question {
            title: "Busy cities",
            prompt: "Show cities with at least 3 customers, along with their customer count.",
            level: 3,
            ordered: false,
            answer: "SELECT city, COUNT(*) FROM customers GROUP BY city HAVING COUNT(*) >= 3",
        },
        Question {
            title: "Units sold",
            prompt: "Show each product name and its total units sold, counting only 'completed' orders. Leave out products with no sales.",
            level: 4,
            ordered: false,
            answer: "SELECT p.name, SUM(i.quantity) FROM order_items i JOIN products p ON p.id = i.product_id JOIN orders o ON o.id = i.order_id WHERE o.status = 'completed' GROUP BY p.id",
        },
        Question {
            title: "Order value",
            prompt: "Show the order id and total value (price x quantity) of every order, highest total first. Break ties by lowest id.",
            level: 4,
            ordered: true,
            answer: "SELECT i.order_id, SUM(p.price * i.quantity) AS total FROM order_items i JOIN products p ON p.id = i.product_id GROUP BY i.order_id ORDER BY total DESC, i.order_id",
        },
        Question {
            title: "Big spenders",
            prompt: "Show the name and total spending of each customer from 'completed' orders, but only those who spent more than the average total of those customers.",
            level: 5,
            ordered: false,
            answer: "WITH t AS (SELECT c.id, c.name, SUM(p.price * i.quantity) AS total FROM customers c JOIN orders o ON o.customer_id = c.id JOIN order_items i ON i.order_id = o.id JOIN products p ON p.id = i.product_id WHERE o.status = 'completed' GROUP BY c.id) SELECT name, total FROM t WHERE total > (SELECT AVG(total) FROM t)",
        },
        Question {
            title: "Category champions",
            prompt: "For each category, show the category, name, and price of its most expensive product.",
            level: 5,
            ordered: false,
            answer: "SELECT category, name, price FROM (SELECT *, RANK() OVER (PARTITION BY category ORDER BY price DESC) AS r FROM products) WHERE r = 1",
        },
        Question {
            title: "Running revenue",
            prompt: "Show the month (format YYYY-MM), that month's revenue, and the cumulative revenue up to that month. Only 'completed' orders, oldest month first.",
            level: 5,
            ordered: true,
            answer: "WITH m AS (SELECT strftime('%Y-%m', o.order_date) AS month, SUM(p.price * i.quantity) AS revenue FROM orders o JOIN order_items i ON i.order_id = o.id JOIN products p ON p.id = i.product_id WHERE o.status = 'completed' GROUP BY month) SELECT month, revenue, SUM(revenue) OVER (ORDER BY month) FROM m ORDER BY month",
        },
        Question {
            title: "Month over month",
            prompt: "Show each month (format YYYY-MM), its revenue from 'completed' orders, and the change from the previous listed month. The first month has a NULL change. Oldest month first.",
            level: 6,
            ordered: true,
            answer: "WITH m AS (SELECT strftime('%Y-%m', o.order_date) AS month, SUM(p.price * i.quantity) AS revenue FROM orders o JOIN order_items i ON i.order_id = o.id JOIN products p ON p.id = i.product_id WHERE o.status = 'completed' GROUP BY month) SELECT month, revenue, revenue - LAG(revenue) OVER (ORDER BY month) FROM m ORDER BY month",
        },
        Question {
            title: "Bought together",
            prompt: "Show every pair of products that appear in the same order, and how many orders contain both. Count every status. List each pair once, with the alphabetically first name on the left.",
            level: 6,
            ordered: false,
            answer: "SELECT a.name, b.name, COUNT(*) FROM order_items x JOIN order_items y ON y.order_id = x.order_id JOIN products a ON a.id = x.product_id JOIN products b ON b.id = y.product_id WHERE a.name < b.name GROUP BY a.id, b.id",
        },
    ],
};

const SEED: &str = "
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT NOT NULL, city TEXT NOT NULL);
CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT NOT NULL, category TEXT NOT NULL, price INTEGER NOT NULL, stock INTEGER NOT NULL);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER NOT NULL, order_date TEXT NOT NULL, status TEXT NOT NULL);
CREATE TABLE order_items (order_id INTEGER NOT NULL, product_id INTEGER NOT NULL, quantity INTEGER NOT NULL);
INSERT INTO customers VALUES
 (1,'Ridho','Bandung'),(2,'Bima','Jakarta'),(3,'Citra','Surabaya'),(4,'Dewa','Jakarta'),
 (5,'Eka','Medan'),(6,'Fajar','Bandung'),(7,'Gita','Jakarta'),(8,'Hana','Surabaya');
INSERT INTO products VALUES
 (1,'Keyboard','Electronics',450000,12),(2,'Mouse','Electronics',150000,40),(3,'Monitor','Electronics',2100000,5),
 (4,'Notebook','Stationery',8000,200),(5,'Pen','Stationery',5000,0),(6,'Gayo Coffee','Food',85000,30),
 (7,'Jasmine Tea','Food',22000,0),(8,'Headset','Electronics',320000,9);
INSERT INTO orders VALUES
 (1,1,'2026-01-05','completed'),(2,2,'2026-01-11','completed'),(3,2,'2026-02-02','cancelled'),(4,3,'2026-02-14','completed'),
 (5,4,'2026-02-20','processing'),(6,1,'2026-03-01','completed'),(7,7,'2026-03-08','completed'),(8,2,'2026-03-15','completed'),
 (9,6,'2026-03-21','cancelled'),(10,4,'2026-04-02','completed');
INSERT INTO order_items VALUES
 (1,1,1),(1,2,2),(2,3,1),(3,6,4),(4,4,20),(4,6,2),(5,2,1),(6,6,3),(7,8,1),(7,2,1),(8,1,2),(9,4,10),(10,3,1),(10,4,5);
";

const HIDDEN: &str = "
INSERT INTO customers VALUES (9,'Indra','Jakarta'),(10,'Joko','Medan'),(11,'Kirana','Bandung');
INSERT INTO products VALUES (9,'Webcam','Electronics',510000,3),(10,'Marker','Stationery',12000,0),(11,'Chocolate','Food',35000,60);
UPDATE products SET price = 95000 WHERE id = 6;
INSERT INTO orders VALUES (11,9,'2026-04-10','completed'),(12,5,'2026-04-18','completed'),(13,3,'2026-05-03','completed'),(14,9,'2026-05-09','cancelled');
INSERT INTO order_items VALUES (11,9,2),(11,11,10),(12,3,3),(13,6,6),(13,9,1),(14,1,1);
";
