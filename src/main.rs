mod auth;
mod config;
mod db;
mod server;

use config::Config;
use db::Database;
use server::AppState;
use std::process;

fn main() {
    let config = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Configuration error: {e}");
            process::exit(1);
        }
    };

    let db = match Database::open(&config.database_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Database error: {e}");
            process::exit(1);
        }
    };

    if let Err(e) = server::run(AppState { config, db }) {
        eprintln!("Server error: {e}");
        process::exit(1);
    }
}
