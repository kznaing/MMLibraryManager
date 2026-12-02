mod auth;
mod config;
mod db;
mod server;

use auth::{generate_random_hex, hash_password_with_salt};
use config::{write_new_dotenv, Config};
use db::Database;
use server::AppState;
use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::sync::{Arc, RwLock};

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("-h" | "--help") => {
            print_help();
            return;
        }
        Some("--hash-password") => {
            run_hash_password(args.get(2).map(String::as_str));
            return;
        }
        Some("--init-env") => {
            let force = args.iter().any(|a| a == "--force");
            run_init_env(force);
            return;
        }
        Some(flag) => {
            eprintln!("Unknown option: {flag}");
            print_help();
            process::exit(1);
        }
        None => {}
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

    let password_hash = Arc::new(RwLock::new(config.admin_password_hash.clone()));
    if let Err(e) = server::run(AppState {
        config,
        db,
        password_hash,
    }) {
        eprintln!("Server error: {e}");
        process::exit(1);
    }
}

fn print_help() {
    println!(
        "Library Manager - Standalone Library Management Server

USAGE:
  library-manager [OPTION]

OPTIONS:
  -h, --help                    Show this help message and exit
  --init-env [--force]          Generate a .env file interactively
  --hash-password [PASSWORD]    Generate a salted ADMIN_PASSWORD_HASH line

ENVIRONMENT (.env):
  ADMIN_USERNAME                Admin login username
  ADMIN_PASSWORD_HASH           Salted SHA-256 hash (salt$sha256_hex)
  SESSION_SECRET                Secret key for signing session tokens
  DATABASE_PATH                 SQLite database file path (default: library.db)
  HOST                          Listen IP address (default: 127.0.0.1)
  PORT                          Listen port (default: 8080)"
    );
}

fn run_hash_password(arg_password: Option<&str>) {
    let password = match arg_password {
        Some(p) => p.to_string(),
        None => prompt_line("Enter password: ", None),
    };
    if password.chars().count() < 8 {
        eprintln!("Password must be at least 8 characters");
        process::exit(1);
    }
    let salt = generate_random_hex(8);
    let hash = hash_password_with_salt(&password, &salt);
    println!("ADMIN_PASSWORD_HASH={hash}");
}

fn run_init_env(force: bool) {
    let env_path = Path::new(".env");
    if env_path.exists() && !force {
        eprintln!(".env already exists. Pass --force to overwrite it.");
        process::exit(1);
    }

    let username = prompt_line("Admin username [admin]: ", Some("admin"));
    let password = prompt_line("Admin password (min 8 chars): ", None);
    if password.chars().count() < 8 {
        eprintln!("Password must be at least 8 characters");
        process::exit(1);
    }
    let host = prompt_line("Listen host [127.0.0.1]: ", Some("127.0.0.1"));
    let port_str = prompt_line("Listen port [8080]: ", Some("8080"));
    let port: u16 = match port_str.parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Invalid port: {port_str}");
            process::exit(1);
        }
    };
    let db_path = prompt_line("SQLite database path [library.db]: ", Some("library.db"));

    let salt = generate_random_hex(8);
    let password_hash = hash_password_with_salt(&password, &salt);
    let session_secret = generate_random_hex(32);

    if let Err(e) = write_new_dotenv(
        env_path,
        &username,
        &password_hash,
        &session_secret,
        &db_path,
        &host,
        port,
        force,
    ) {
        eprintln!("Failed to generate .env: {e}");
        process::exit(1);
    }
    println!("Generated .env successfully.");
}

fn prompt_line(prompt: &str, default: Option<&str>) -> String {
    eprint!("{prompt}");
    let _ = io::stderr().flush();
    let mut input = String::new();
    if let Err(e) = io::stdin().read_line(&mut input) {
        eprintln!("Failed to read input: {e}");
        process::exit(1);
    }
    let trimmed = input.trim_end_matches(&['\r', '\n'][..]).trim();
    if trimmed.is_empty() {
        default.unwrap_or("").to_string()
    } else {
        trimmed.to_string()
    }
}
