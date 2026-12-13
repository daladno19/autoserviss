PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS clients (
 id INTEGER PRIMARY KEY, first_name TEXT NOT NULL CHECK(length(trim(first_name)) > 0),
 last_name TEXT NOT NULL CHECK(length(trim(last_name)) > 0), phone TEXT NOT NULL DEFAULT '', email TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS cars (
 id INTEGER PRIMARY KEY, client_id INTEGER NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
 brand TEXT NOT NULL CHECK(length(trim(brand)) > 0), model TEXT NOT NULL CHECK(length(trim(model)) > 0),
 year INTEGER NOT NULL CHECK(year >= 1886), reg_number TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK(length(reg_number) BETWEEN 1 AND 10)
);
CREATE TABLE IF NOT EXISTS service_jobs (
 id INTEGER PRIMARY KEY, car_id INTEGER NOT NULL REFERENCES cars(id) ON DELETE RESTRICT,
 date TEXT NOT NULL CHECK(length(date) = 10), description TEXT NOT NULL CHECK(length(trim(description)) > 0),
 cost_cents INTEGER NOT NULL CHECK(cost_cents >= 0)
);
CREATE INDEX IF NOT EXISTS idx_cars_client ON cars(client_id);
CREATE INDEX IF NOT EXISTS idx_jobs_car ON service_jobs(car_id);
