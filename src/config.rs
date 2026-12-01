use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Config {
    pub admin_username: String,
    pub admin_password_hash: String,
    pub session_secret: String,
    pub database_path: String,
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let dotenv = parse_dotenv(Path::new(".env"));

        let get_val = |key: &str| -> Option<String> {
            env::var(key)
                .ok()
                .filter(|v| !v.is_empty())
                .or_else(|| dotenv.get(key).cloned().filter(|v| !v.is_empty()))
        };

        let admin_username = get_val("ADMIN_USERNAME")
            .ok_or_else(|| "ADMIN_USERNAME must be set in .env or environment".to_string())?;
        let admin_password_hash = get_val("ADMIN_PASSWORD_HASH")
            .ok_or_else(|| "ADMIN_PASSWORD_HASH must be set in .env or environment".to_string())?;
        let session_secret = get_val("SESSION_SECRET")
            .unwrap_or_else(|| format!("{}:{}:library-manager-fallback", admin_username, admin_password_hash));
        let database_path = get_val("DATABASE_PATH").unwrap_or_else(|| "library.db".to_string());
        let host = get_val("HOST").unwrap_or_else(|| "127.0.0.1".to_string());
        let port = get_val("PORT")
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8080);

        Ok(Self {
            admin_username,
            admin_password_hash,
            session_secret,
            database_path,
            host,
            port,
        })
    }
}

fn parse_dotenv(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(content) = fs::read_to_string(path) else {
        return map;
    };

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line).trim();
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let mut val = v.trim().to_string();
            if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
                || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
            {
                val = val[1..val.len() - 1].to_string();
            }
            if !key.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}
