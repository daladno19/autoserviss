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
