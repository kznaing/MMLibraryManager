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

pub fn update_dotenv_key(path: &Path, key: &str, value: &str) -> Result<(), String> {
    let existing = fs::read_to_string(path).unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;

    for raw_line in existing.lines() {
        let trimmed = raw_line.trim();
        let candidate = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim();
        if let Some((k, _)) = candidate.split_once('=') {
            if k.trim() == key && !trimmed.starts_with('#') {
                lines.push(format!("{key}={value}"));
                replaced = true;
                continue;
            }
        }
        lines.push(raw_line.to_string());
    }

    if !replaced {
        lines.push(format!("{key}={value}"));
    }

    let mut content = lines.join("\n");
    content.push('\n');
    write_atomic(path, content.as_bytes())
}

pub fn write_new_dotenv(
    path: &Path,
    username: &str,
    password_hash: &str,
    session_secret: &str,
    db_path: &str,
    host: &str,
    port: u16,
    force: bool,
) -> Result<(), String> {
    if path.exists() && !force {
        return Err(format!(
            "{} already exists. Pass --force to overwrite it.",
            path.display()
        ));
    }

    let content = format!(
        "ADMIN_USERNAME={username}\nADMIN_PASSWORD_HASH={password_hash}\nSESSION_SECRET={session_secret}\nDATABASE_PATH={db_path}\nHOST={host}\nPORT={port}\n"
    );
    write_atomic(path, content.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = parent.join(format!(".env.tmp.{}", std::process::id()));
    if fs::write(&tmp, bytes).is_ok() {
        if fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        let _ = fs::remove_file(&tmp);
    }
    fs::write(path, bytes).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dotenv_update_and_write_new() {
        let dir = std::env::temp_dir().join(format!("lm_cfg_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let env_path = dir.join(".env");

        write_new_dotenv(
            &env_path,
            "admin",
            "salt$hash1",
            "secret123",
            "library.db",
            "127.0.0.1",
            8080,
            true,
        )
        .unwrap();

        // Refuses overwrite without force
        assert!(write_new_dotenv(
            &env_path,
            "admin",
            "salt$hash1",
            "secret123",
            "library.db",
            "127.0.0.1",
            8080,
            false
        )
        .is_err());

        update_dotenv_key(&env_path, "ADMIN_PASSWORD_HASH", "newsalt$hash2").unwrap();
        let map = parse_dotenv(&env_path);
        assert_eq!(map.get("ADMIN_USERNAME").map(String::as_str), Some("admin"));
        assert_eq!(
            map.get("ADMIN_PASSWORD_HASH").map(String::as_str),
            Some("newsalt$hash2")
        );
        assert_eq!(
            map.get("SESSION_SECRET").map(String::as_str),
            Some("secret123")
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
