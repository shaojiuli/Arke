//! `arke.exe`. Everything is in the library (`arke_app`, `lib.rs`); this only starts it, so
//! tests and benchmarks can use the same code.

// The local Notes build runs as a desktop app in all profiles.
#![windows_subsystem = "windows"]

fn main() -> std::process::ExitCode {
    arke_app::run()
}
