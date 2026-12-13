# Autoservisa reģistrs

RTU studiju projekts kursā Vizuālā programmēšana. Lokāla darbvirsmas lietotne latviešu valodā: Rust, eframe/egui, SQLite (rusqlite).

## Linux (Ubuntu/Debian)

Install a current stable Rust toolchain using https://rustup.rs/ and native dependencies:

```bash
sudo apt update
sudo apt install build-essential pkg-config libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
cargo run
cargo test
cargo build --release
```

Run `./target/release/autoserviss` from a writable directory. SQLite creates `autoserviss.db` in the working directory on first launch. Optionally supply a different database path: `cargo run -- /path/to/registry.db`. Keep the same database file between launches. Back it up while the app is closed.

## Windows (cross-compile from Linux)

```bash
sudo apt install mingw-w64
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Output: `target/x86_64-pc-windows-gnu/release/autoserviss.exe`. Test on Windows and use a writable working directory. Alternatively build natively with Rust/MSVC and Visual Studio C++ Build Tools.

## Usage

1. Klienti: add a client (first/last name required, optional phone/email).
2. Automašīnas: add a car and choose its owner. Search by registration, owner, or other visible data.
3. Servisa darbi: add a job and choose its car. Enter date as YYYY-MM-DD and price as e.g. 85.50 or 85,50.
4. Click a record cell to select the row; Labot or double-click to edit. Dzēst asks for confirmation.
5. Select a car and click Servisa vēsture, or choose a car in the service-job filter.
6. Clients with cars and cars with service jobs cannot be deleted until associated records are removed or reassigned.

## Source

- `main.rs`: native application entry point.
- `app.rs`: egui views, application state, record editor, search and CRUD actions.
- `models.rs`: Client, Car, ServiceJob, Tab.
- `database.rs`: database connection, parameterized CRUD, integration-style unit test.
- `schema.sql`: three related tables, constraints and indexes.
- `validation.rs`: required fields, year, registration, date, monetary parsing and tests.

Costs are stored as integer cents. Registration numbers are normalized to uppercase. Database foreign keys are enabled on connection. The app starts empty; no sample records are inserted.

## Manual acceptance checks

- Create a client, two cars for that client, and two jobs for one car.
- Edit each type of record; close and relaunch to verify persistence.
- Search for the client by name in Automašīnas and by registration number.
- Open Servisa vēsture and verify that only the chosen car's jobs appear.
- Try empty required fields, future year, duplicate registration, invalid date and negative costs.
- Try deleting a client with cars and a car with jobs; verify rejection. Delete in reverse dependency order.

Dependency versions are intentionally pinned for egui/eframe and rusqlite. Cargo generates Cargo.lock on the first successful build; commit it for reproducibility. This source package has not been compiled or run in the generation environment.
