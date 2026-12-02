use crate::auth::{
    create_token, generate_random_hex, hash_password_with_salt, verify_credentials, verify_token,
};
use crate::config::{update_dotenv_key, Config};
use crate::db::{BookInput, Database, DbError, UserInput};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::thread;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const INDEX_HTML: &str = include_str!("../frontend/index.html");
const STYLE_CSS: &str = include_str!("../frontend/style.css");
const APP_JS: &str = include_str!("../frontend/app.js");
const MANIFEST_JSON: &str = include_str!("../frontend/manifest.json");
const SW_JS: &str = include_str!("../frontend/sw.js");
const ICON_SVG: &str = include_str!("../frontend/icon.svg");

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: Database,
    pub password_hash: Arc<RwLock<String>>,
}

#[derive(Deserialize)]
struct LoginReq {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct ChangePasswordReq {
    current_password: String,
    new_password: String,
}

#[derive(Deserialize)]
struct ReplaceUuidReq {
    uuid: String,
}

#[derive(Deserialize)]
struct BorrowReturnReq {
    book_uuid: String,
    user_uuid: String,
    #[serde(default)]
    is_damaged: bool,
}

#[derive(Serialize)]
struct ErrorResp {
    error: String,
}

pub fn run(state: AppState) -> Result<(), String> {
    let addr = format!("{}:{}", state.config.host, state.config.port);
    let server = Arc::new(Server::http(&addr).map_err(|e| format!("Failed to bind {addr}: {e}"))?);
    println!("Library Manager listening on http://{addr}");

    let mut handles = Vec::new();
    for _ in 0..4 {
        let srv = Arc::clone(&server);
        let st = state.clone();
        handles.push(thread::spawn(move || {
            for mut req in srv.incoming_requests() {
                let resp = handle_request(&mut req, &st);
                let _ = req.respond(resp);
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }
    Ok(())
}

fn handle_request(req: &mut Request, state: &AppState) -> Response<std::io::Cursor<Vec<u8>>> {
    let raw_url = req.url().to_string();
    let (path, query_str) = raw_url.split_once('?').unwrap_or((&raw_url, ""));
    let method = req.method().clone();

    // Static embedded PWA assets
    if method == Method::Get {
        match path {
            "/" | "/index.html" => return static_resp(INDEX_HTML, "text/html; charset=utf-8"),
            "/style.css" => return static_resp(STYLE_CSS, "text/css; charset=utf-8"),
            "/app.js" => return static_resp(APP_JS, "application/javascript; charset=utf-8"),
            "/manifest.json" | "/manifest.webmanifest" => {
                return static_resp(MANIFEST_JSON, "application/manifest+json; charset=utf-8")
            }
            "/sw.js" => return static_resp(SW_JS, "application/javascript; charset=utf-8"),
            "/icon.svg" => return static_resp(ICON_SVG, "image/svg+xml"),
            "/api/health" => return json_resp(200, &serde_json::json!({ "status": "ok" })),
            _ => {}
        }
    }

    // Auth endpoints
    if method == Method::Post && path == "/api/login" {
        return handle_login(req, state);
    }
    if method == Method::Post && path == "/api/logout" {
        let mut resp = json_resp(200, &serde_json::json!({ "ok": true }));
        if let Ok(h) = Header::from_bytes(
            b"Set-Cookie",
            b"lm_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        ) {
            resp.add_header(h);
        }
        return resp;
    }

    // Protected API routes
    if path.starts_with("/api/") {
        let Some(username) = authenticate(req, &state.config.session_secret) else {
            return err_resp(401, "Unauthorized: please log in");
        };

        if method == Method::Get && path == "/api/me" {
            return json_resp(200, &serde_json::json!({ "username": username }));
        }
        if method == Method::Post && path == "/api/change-password" {
            return handle_change_password(req, state);
        }

        return route_api(req, method, path, query_str, &state.db);
    }

    // SPA fallback for non-API GET routes
    if method == Method::Get {
        return static_resp(INDEX_HTML, "text/html; charset=utf-8");
    }

    err_resp(404, "Not found")
}

fn route_api(
    req: &mut Request,
    method: Method,
    path: &str,
    query_str: &str,
    db: &Database,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    // segs[0] == "api"
    match (method, segs.as_slice()) {
        // Books
        (Method::Get, ["api", "books"]) => {
            let q = query_param(query_str, "q");
            let filter = query_param(query_str, "filter");
            let limit = query_param(query_str, "limit")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(20);
            let offset = query_param(query_str, "offset")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            match db.list_books(q.as_deref(), filter.as_deref(), limit, offset) {
                Ok(page) => json_resp(200, &page),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "books", id_str, "photo"]) => match id_str.parse::<i64>() {
            Ok(id) => match db.get_book_photo(id) {
                Ok(data_url) => photo_resp(&data_url),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid book id"),
        },
        (Method::Post, ["api", "books"]) => {
            let input: BookInput = match read_json(req) {
                Ok(v) => v,
                Err(r) => return r,
            };
            match db.create_book(input) {
                Ok(b) => json_resp(201, &b),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "books", "by-uuid", uuid]) => {
            let decoded = url_decode(uuid);
            match db.get_book_by_uuid(&decoded) {
                Ok(b) => json_resp(200, &b),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "books", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.get_book_by_id(id) {
                Ok(b) => json_resp(200, &b),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid book id"),
        },
        (Method::Put, ["api", "books", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => {
                let input: BookInput = match read_json(req) {
                    Ok(v) => v,
                    Err(r) => return r,
                };
                match db.update_book(id, input) {
                    Ok(b) => json_resp(200, &b),
                    Err(e) => db_err_resp(e),
                }
            }
            Err(_) => err_resp(400, "Invalid book id"),
        },
        (Method::Patch, ["api", "books", id_str, "uuid"]) => match id_str.parse::<i64>() {
            Ok(id) => {
                let body: ReplaceUuidReq = match read_json(req) {
                    Ok(v) => v,
                    Err(r) => return r,
                };
                match db.replace_book_uuid(id, &body.uuid) {
                    Ok(b) => json_resp(200, &b),
                    Err(e) => db_err_resp(e),
                }
            }
            Err(_) => err_resp(400, "Invalid book id"),
        },
        (Method::Delete, ["api", "books", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.delete_book(id) {
                Ok(()) => json_resp(200, &serde_json::json!({ "deleted": true })),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid book id"),
        },

        // Users
        (Method::Get, ["api", "users"]) => {
            let q = query_param(query_str, "q");
            let limit = query_param(query_str, "limit")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(20);
            let offset = query_param(query_str, "offset")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            match db.list_users(q.as_deref(), limit, offset) {
                Ok(page) => json_resp(200, &page),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "users", id_str, "photo"]) => match id_str.parse::<i64>() {
            Ok(id) => match db.get_user_photo(id) {
                Ok(data_url) => photo_resp(&data_url),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid user id"),
        },
        (Method::Post, ["api", "users"]) => {
            let input: UserInput = match read_json(req) {
                Ok(v) => v,
                Err(r) => return r,
            };
            match db.create_user(input) {
                Ok(u) => json_resp(201, &u),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "users", "by-uuid", uuid]) => {
            let decoded = url_decode(uuid);
            match db.get_user_by_uuid(&decoded) {
                Ok(u) => json_resp(200, &u),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Get, ["api", "users", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.get_user_by_id(id) {
                Ok(u) => json_resp(200, &u),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid user id"),
        },
        (Method::Put, ["api", "users", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => {
                let input: UserInput = match read_json(req) {
                    Ok(v) => v,
                    Err(r) => return r,
                };
                match db.update_user(id, input) {
                    Ok(u) => json_resp(200, &u),
                    Err(e) => db_err_resp(e),
                }
            }
            Err(_) => err_resp(400, "Invalid user id"),
        },
        (Method::Patch, ["api", "users", id_str, "uuid"]) => match id_str.parse::<i64>() {
            Ok(id) => {
                let body: ReplaceUuidReq = match read_json(req) {
                    Ok(v) => v,
                    Err(r) => return r,
                };
                match db.replace_user_uuid(id, &body.uuid) {
                    Ok(u) => json_resp(200, &u),
                    Err(e) => db_err_resp(e),
                }
            }
            Err(_) => err_resp(400, "Invalid user id"),
        },
        (Method::Delete, ["api", "users", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.delete_user(id) {
                Ok(()) => json_resp(200, &serde_json::json!({ "deleted": true })),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid user id"),
        },

        // Borrow & Return
        (Method::Post, ["api", "borrow"]) => {
            let body: BorrowReturnReq = match read_json(req) {
                Ok(v) => v,
                Err(r) => return r,
            };
            match db.record_borrow(&body.book_uuid, &body.user_uuid) {
                Ok(rec) => json_resp(201, &rec),
                Err(e) => db_err_resp(e),
            }
        }
        (Method::Post, ["api", "return"]) => {
            let body: BorrowReturnReq = match read_json(req) {
                Ok(v) => v,
                Err(r) => return r,
            };
            match db.record_return(&body.book_uuid, &body.user_uuid, body.is_damaged) {
                Ok(rec) => json_resp(201, &rec),
                Err(e) => db_err_resp(e),
            }
        }

        // Analysis
        (Method::Get, ["api", "analysis", "summary"]) => match db.analysis_summary() {
            Ok(s) => json_resp(200, &s),
            Err(e) => db_err_resp(e),
        },
        (Method::Get, ["api", "analysis", "users"]) => match db.analysis_users() {
            Ok(s) => json_resp(200, &s),
            Err(e) => db_err_resp(e),
        },
        (Method::Get, ["api", "analysis", "users", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.analysis_user_detail(id) {
                Ok(d) => json_resp(200, &d),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid user id"),
        },
        (Method::Get, ["api", "analysis", "books"]) => match db.analysis_books() {
            Ok(s) => json_resp(200, &s),
            Err(e) => db_err_resp(e),
        },
        (Method::Get, ["api", "analysis", "books", id_str]) => match id_str.parse::<i64>() {
            Ok(id) => match db.analysis_book_detail(id) {
                Ok(d) => json_resp(200, &d),
                Err(e) => db_err_resp(e),
            },
            Err(_) => err_resp(400, "Invalid book id"),
        },

        // Backup
        (Method::Get, ["api", "backup"]) => match db.export_backup_bytes() {
            Ok(bytes) => {
                let mut resp = Response::from_data(bytes).with_status_code(StatusCode(200));
                if let Ok(h) = Header::from_bytes(b"Content-Type", b"application/octet-stream") {
                    resp.add_header(h);
                }
                if let Ok(h) = Header::from_bytes(
                    b"Content-Disposition",
                    b"attachment; filename=\"library-backup.db\"",
                ) {
                    resp.add_header(h);
                }
                if let Ok(h) = Header::from_bytes(b"Cache-Control", b"no-store") {
                    resp.add_header(h);
                }
                resp
            }
            Err(e) => db_err_resp(e),
        },

        _ => err_resp(404, "API endpoint not found"),
    }
}

fn handle_login(req: &mut Request, state: &AppState) -> Response<std::io::Cursor<Vec<u8>>> {
    let body: LoginReq = match read_json(req) {
        Ok(v) => v,
        Err(r) => return r,
    };

    let current_hash = match state.password_hash.read() {
        Ok(guard) => guard.clone(),
        Err(_) => return err_resp(500, "Internal state lock error"),
    };

    if !verify_credentials(
        &body.username,
        &body.password,
        &state.config.admin_username,
        &current_hash,
    ) {
        return err_resp(401, "Invalid username or password");
    }

    let token = create_token(&body.username, &state.config.session_secret);
    let mut resp = json_resp(
        200,
        &serde_json::json!({
            "token": token,
            "username": body.username
        }),
    );
    let cookie = format!(
        "lm_session={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}",
        60 * 60 * 24 * 7
    );
    if let Ok(h) = Header::from_bytes(b"Set-Cookie", cookie.as_bytes()) {
        resp.add_header(h);
    }
    resp
}

fn handle_change_password(
    req: &mut Request,
    state: &AppState,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let body: ChangePasswordReq = match read_json(req) {
        Ok(v) => v,
        Err(r) => return r,
    };

    if body.new_password.chars().count() < 8 {
        return err_resp(400, "New password must be at least 8 characters");
    }

    let current_hash = match state.password_hash.read() {
        Ok(guard) => guard.clone(),
        Err(_) => return err_resp(500, "Internal state lock error"),
    };

    if !verify_credentials(
        &state.config.admin_username,
        &body.current_password,
        &state.config.admin_username,
        &current_hash,
    ) {
        return err_resp(401, "Current password is incorrect");
    }

    let salt = generate_random_hex(8);
    let new_hash = hash_password_with_salt(&body.new_password, &salt);

    if let Err(e) = update_dotenv_key(Path::new(".env"), "ADMIN_PASSWORD_HASH", &new_hash) {
        return err_resp(500, &format!("Failed to update .env: {e}"));
    }

    match state.password_hash.write() {
        Ok(mut guard) => *guard = new_hash,
        Err(_) => return err_resp(500, "Internal state lock error"),
    }

    json_resp(200, &serde_json::json!({ "ok": true }))
}

fn authenticate(req: &Request, secret: &str) -> Option<String> {
    for h in req.headers() {
        if h.field.equiv("Authorization") {
            let val = h.value.as_str().trim();
            if let Some(token) = val.strip_prefix("Bearer ") {
                if let Some(user) = verify_token(token.trim(), secret) {
                    return Some(user);
                }
            }
        }
    }
    for h in req.headers() {
        if h.field.equiv("Cookie") {
            for part in h.value.as_str().split(';') {
                if let Some((k, v)) = part.trim().split_once('=') {
                    if k.trim() == "lm_session" {
                        if let Some(user) = verify_token(v.trim(), secret) {
                            return Some(user);
                        }
                    }
                }
            }
        }
    }
    None
}

fn read_json<T: for<'de> Deserialize<'de>>(
    req: &mut Request,
) -> Result<T, Response<std::io::Cursor<Vec<u8>>>> {
    let mut buf = Vec::new();
    if let Err(e) = req.as_reader().take(1024 * 1024).read_to_end(&mut buf) {
        return Err(err_resp(400, &format!("Failed to read body: {e}")));
    }
    serde_json::from_slice(&buf).map_err(|e| err_resp(400, &format!("Invalid JSON: {e}")))
}

fn static_resp(body: &str, content_type: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut resp = Response::from_string(body).with_status_code(StatusCode(200));
    if let Ok(h) = Header::from_bytes(b"Content-Type", content_type.as_bytes()) {
        resp.add_header(h);
    }
    resp
}

fn json_resp<T: Serialize>(status: u16, value: &T) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());
    let mut resp = Response::from_string(body).with_status_code(StatusCode(status));
    if let Ok(h) = Header::from_bytes(b"Content-Type", b"application/json; charset=utf-8") {
        resp.add_header(h);
    }
    resp
}

fn err_resp(status: u16, msg: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    json_resp(
        status,
        &ErrorResp {
            error: msg.to_string(),
        },
    )
}

fn photo_resp(data_url: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let (content_type, b64) = if let Some(rest) = data_url.strip_prefix("data:") {
        if let Some((meta, payload)) = rest.split_once(',') {
            let mime = meta.split(';').next().unwrap_or("image/jpeg");
            (mime, payload)
        } else {
            return err_resp(500, "Invalid stored photo data");
        }
    } else {
        ("image/jpeg", data_url)
    };

    let Some(bytes) = decode_base64(b64) else {
        return err_resp(500, "Failed to decode photo");
    };

    let mut resp = Response::from_data(bytes).with_status_code(StatusCode(200));
    if let Ok(h) = Header::from_bytes(b"Content-Type", content_type.as_bytes()) {
        resp.add_header(h);
    }
    if let Ok(h) = Header::from_bytes(b"Cache-Control", b"private, max-age=86400") {
        resp.add_header(h);
    }
    resp
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for &b in input.as_bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

fn db_err_resp(err: DbError) -> Response<std::io::Cursor<Vec<u8>>> {
    match err {
        DbError::NotFound(m) => err_resp(404, &m),
        DbError::Conflict(m) => err_resp(409, &m),
        DbError::Validation(m) => err_resp(400, &m),
        DbError::Internal(m) => err_resp(500, &m),
    }
}

fn query_param(query_str: &str, key: &str) -> Option<String> {
    for pair in query_str.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
