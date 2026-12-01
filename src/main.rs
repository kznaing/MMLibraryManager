mod auth;
mod config;
mod db;
mod server;

use auth::hash_password_with_salt;
use config::Config;
use db::Database;
use server::AppState;
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--hash-password") {
        let password = match args.get(2) {
            Some(p) => p.clone(),
            None => {
                eprint!("Enter password: ");
                let mut input = String::new();
                if let Err(e) = io::stdin().read_line(&mut input) {
                    eprintln!("Failed to read password: {e}");
                    process::exit(1);
                }
                input.trim_end_matches(&['\r', '\n'][..]).to_string()
            }
        };
        if password.is_empty() {
            eprintln!("Password cannot be empty");
            process::exit(1);
        }
        let salt = generate_salt();
        let hash = hash_password_with_salt(&password, &salt);
        println!("ADMIN_PASSWORD_HASH={hash}");
        return;
    }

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

fn generate_salt() -> String {
    let mut buf = [0u8; 8];
    if let Ok(mut f) = File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf.iter().map(|b| format!("{b:02x}")).collect();
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
