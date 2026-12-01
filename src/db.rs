use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: i64,
    pub uuid: String,
    pub name: String,
    pub writer: String,
    pub edition: String,
    pub year: Option<i64>,
    pub pages: Option<i64>,
    pub cover_photo: String,
    pub has_photo: bool,
    pub is_damaged: bool,
    pub created_at: String,
    pub updated_at: String,
    pub is_borrowed: bool,
    pub borrowed_days: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct BookInput {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub writer: String,
    #[serde(default)]
    pub edition: String,
    pub year: Option<i64>,
    pub pages: Option<i64>,
    #[serde(default)]
    pub cover_photo: String,
    #[serde(default)]
    pub is_damaged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub uuid: String,
    pub name: String,
    pub position: String,
    pub department: String,
    pub phone: String,
    pub address: String,
    pub photo: String,
    pub has_photo: bool,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub active_borrows: i64,
}

#[derive(Debug, Serialize)]
pub struct Paginated<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct UserInput {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub position: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub photo: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct BorrowRecord {
    pub id: i64,
    pub book_id: i64,
    pub user_id: i64,
    pub book_uuid: String,
    pub book_name: String,
    pub user_uuid: String,
    pub user_name: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
pub struct ActiveBorrow {
    pub book_id: i64,
    pub book_uuid: String,
    pub book_name: String,
    pub writer: String,
    pub user_id: i64,
    pub user_uuid: String,
    pub user_name: String,
    pub department: String,
    pub borrowed_at: String,
}

#[derive(Debug, Serialize)]
pub struct ActivityItem {
    pub kind: String,
    pub id: i64,
    pub book_id: i64,
    pub book_name: String,
    pub user_id: i64,
    pub user_name: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
pub struct BookSummaryRow {
    pub book_id: i64,
    pub uuid: String,
    pub name: String,
    pub writer: String,
    pub borrow_count: i64,
    pub return_count: i64,
    pub is_borrowed: bool,
}

#[derive(Debug, Serialize)]
pub struct UserSummaryRow {
    pub user_id: i64,
    pub uuid: String,
    pub name: String,
    pub position: String,
    pub department: String,
    pub borrow_count: i64,
    pub return_count: i64,
    pub currently_borrowed: i64,
}

#[derive(Debug, Serialize)]
pub struct AnalysisSummary {
    pub total_books: i64,
    pub total_users: i64,
    pub total_borrows: i64,
    pub total_returns: i64,
    pub currently_borrowed: i64,
    pub active_borrows: Vec<ActiveBorrow>,
    pub top_books: Vec<BookSummaryRow>,
    pub top_users: Vec<UserSummaryRow>,
    pub recent_activity: Vec<ActivityItem>,
}

#[derive(Debug, Serialize)]
pub struct UserAnalysisDetail {
    pub user: User,
    pub borrow_count: i64,
    pub return_count: i64,
    pub currently_borrowed_count: i64,
    pub current_books: Vec<ActiveBorrow>,
    pub history: Vec<ActivityItem>,
}

#[derive(Debug, Serialize)]
pub struct BookAnalysisDetail {
    pub book: Book,
    pub borrow_count: i64,
    pub return_count: i64,
    pub current_holder: Option<ActiveBorrow>,
    pub history: Vec<ActivityItem>,
}

#[derive(Debug)]
pub enum DbError {
    NotFound(String),
    Conflict(String),
    Validation(String),
    Internal(String),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::NotFound(m) | DbError::Conflict(m) | DbError::Validation(m) | DbError::Internal(m) => {
                write!(f, "{m}")
            }
        }
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        if let rusqlite::Error::SqliteFailure(e, _) = &err {
            if e.code == rusqlite::ErrorCode::ConstraintViolation {
                return DbError::Conflict(format!("Duplicate or constraint violation: {err}"));
            }
        }
        DbError::Internal(err.to_string())
    }
}

impl Database {
    pub fn open(path: &str) -> Result<Self, DbError> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;

            CREATE TABLE IF NOT EXISTS books (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                uuid TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                writer TEXT NOT NULL DEFAULT '',
                edition TEXT NOT NULL DEFAULT '',
                year INTEGER,
                pages INTEGER,
                cover_photo TEXT NOT NULL DEFAULT '',
                is_damaged INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                uuid TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                position TEXT NOT NULL DEFAULT '',
                department TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                photo TEXT NOT NULL DEFAULT '',
                is_active INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS borrows (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                borrowed_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS returns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                is_damaged INTEGER NOT NULL DEFAULT 0,
                returned_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_borrows_book ON borrows(book_id);
            CREATE INDEX IF NOT EXISTS idx_borrows_user ON borrows(user_id);
            CREATE INDEX IF NOT EXISTS idx_returns_book ON returns(book_id);
            CREATE INDEX IF NOT EXISTS idx_returns_user ON returns(user_id);
            ",
        )?;
        ensure_column(&conn, "books", "cover_photo", "TEXT NOT NULL DEFAULT ''")?;
        ensure_column(&conn, "books", "is_damaged", "INTEGER NOT NULL DEFAULT 0")?;
        ensure_column(&conn, "users", "photo", "TEXT NOT NULL DEFAULT ''")?;
        ensure_column(&conn, "users", "is_active", "INTEGER NOT NULL DEFAULT 1")?;
        ensure_column(&conn, "returns", "is_damaged", "INTEGER NOT NULL DEFAULT 0")?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn list_books(
        &self,
        query: Option<&str>,
        filter: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Paginated<Book>, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let pattern = query
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| format!("%{q}%"));

        let limit = limit.clamp(1, 100);
        let offset = offset.max(0);

        let (filter_clause, order_clause) = match filter {
            Some("not_returned") => (
                "AND is_borrowed = 1",
                "ORDER BY COALESCE(borrowed_days, 0) DESC, b.id DESC",
            ),
            Some("damaged") => ("AND b.is_damaged = 1", "ORDER BY b.id DESC"),
            _ => ("", "ORDER BY b.id DESC"),
        };

        let base_cte = "
            SELECT
                b.id, b.uuid, b.name, b.writer, b.edition, b.year, b.pages,
                '' AS cover_photo,
                (length(b.cover_photo) > 0) AS has_photo,
                b.is_damaged, b.created_at, b.updated_at,
                ((SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) -
                 (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id)) > 0 AS is_borrowed,
                CASE
                    WHEN ((SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) -
                          (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id)) > 0
                    THEN MAX(0, CAST(julianday('now') - julianday((SELECT MAX(br2.borrowed_at) FROM borrows br2 WHERE br2.book_id = b.id)) AS INTEGER))
                    ELSE NULL
                END AS borrowed_days
            FROM books b
            WHERE (?1 IS NULL OR b.name LIKE ?1 OR b.writer LIKE ?1 OR b.uuid LIKE ?1 OR b.edition LIKE ?1)
        ";

        let count_sql = format!("SELECT COUNT(*) FROM ({base_cte}) b WHERE 1=1 {filter_clause}");
        let total: i64 = conn.query_row(&count_sql, params![pattern], |r| r.get(0))?;

        let sql = format!(
            "SELECT * FROM ({base_cte}) b WHERE 1=1 {filter_clause} {order_clause} LIMIT ?2 OFFSET ?3"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![pattern, limit, offset], map_book_row)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(Paginated {
            items,
            total,
            limit,
            offset,
        })
    }

    pub fn get_book_photo(&self, id: i64) -> Result<String, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let photo: Option<String> = conn
            .query_row(
                "SELECT cover_photo FROM books WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        match photo {
            Some(p) if !p.is_empty() => Ok(p),
            _ => Err(DbError::NotFound("Book photo not found".into())),
        }
    }

    pub fn get_book_by_id(&self, id: i64) -> Result<Book, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        query_book_where(&conn, "b.id = ?1", params![id])?
            .ok_or_else(|| DbError::NotFound("Book not found".into()))
    }

    pub fn get_book_by_uuid(&self, uuid: &str) -> Result<Book, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        query_book_where(&conn, "b.uuid = ?1", params![uuid.trim()])?
            .ok_or_else(|| DbError::NotFound("Book with that QR UUID not found".into()))
    }

    pub fn create_book(&self, input: BookInput) -> Result<Book, DbError> {
        let uuid = input.uuid.trim().to_string();
        let name = input.name.trim().to_string();
        if uuid.is_empty() || name.is_empty() {
            return Err(DbError::Validation("Book UUID and name are required".into()));
        }
        let id = {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            conn.execute(
                "INSERT INTO books (uuid, name, writer, edition, year, pages, cover_photo, is_damaged) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    uuid,
                    name,
                    input.writer.trim(),
                    input.edition.trim(),
                    input.year,
                    input.pages,
                    input.cover_photo.trim(),
                    input.is_damaged as i64
                ],
            )?;
            conn.last_insert_rowid()
        };
        self.get_book_by_id(id)
    }

    pub fn update_book(&self, id: i64, input: BookInput) -> Result<Book, DbError> {
        let uuid = input.uuid.trim().to_string();
        let name = input.name.trim().to_string();
        if uuid.is_empty() || name.is_empty() {
            return Err(DbError::Validation("Book UUID and name are required".into()));
        }
        {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            let changed = conn.execute(
                "UPDATE books SET uuid = ?1, name = ?2, writer = ?3, edition = ?4, year = ?5, pages = ?6, cover_photo = ?7, is_damaged = ?8, updated_at = datetime('now') WHERE id = ?9",
                params![
                    uuid,
                    name,
                    input.writer.trim(),
                    input.edition.trim(),
                    input.year,
                    input.pages,
                    input.cover_photo.trim(),
                    input.is_damaged as i64,
                    id
                ],
            )?;
            if changed == 0 {
                return Err(DbError::NotFound("Book not found".into()));
            }
        }
        self.get_book_by_id(id)
    }

    pub fn replace_book_uuid(&self, id: i64, new_uuid: &str) -> Result<Book, DbError> {
        let uuid = new_uuid.trim();
        if uuid.is_empty() {
            return Err(DbError::Validation("New QR UUID is required".into()));
        }
        {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            let changed = conn.execute(
                "UPDATE books SET uuid = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![uuid, id],
            )?;
            if changed == 0 {
                return Err(DbError::NotFound("Book not found".into()));
            }
        }
        self.get_book_by_id(id)
    }

    pub fn delete_book(&self, id: i64) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let changed = conn.execute("DELETE FROM books WHERE id = ?1", params![id])?;
        if changed == 0 {
            return Err(DbError::NotFound("Book not found".into()));
        }
        Ok(())
    }

    pub fn list_users(
        &self,
        query: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Paginated<User>, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let pattern = query
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| format!("%{q}%"));

        let limit = limit.clamp(1, 100);
        let offset = offset.max(0);

        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM users u WHERE (?1 IS NULL OR u.name LIKE ?1 OR u.position LIKE ?1 OR u.department LIKE ?1 OR u.phone LIKE ?1 OR u.uuid LIKE ?1)",
            params![pattern],
            |r| r.get(0),
        )?;

        let sql = "
            SELECT
                u.id, u.uuid, u.name, u.position, u.department, u.phone, u.address,
                '' AS photo,
                (length(u.photo) > 0) AS has_photo,
                u.is_active, u.created_at, u.updated_at,
                ((SELECT COUNT(*) FROM borrows br WHERE br.user_id = u.id) -
                 (SELECT COUNT(*) FROM returns rt WHERE rt.user_id = u.id)) AS active_borrows
            FROM users u
            WHERE (?1 IS NULL OR u.name LIKE ?1 OR u.position LIKE ?1 OR u.department LIKE ?1 OR u.phone LIKE ?1 OR u.uuid LIKE ?1)
            ORDER BY u.id DESC
            LIMIT ?2 OFFSET ?3
        ";
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![pattern, limit, offset], map_user_row)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(Paginated {
            items,
            total,
            limit,
            offset,
        })
    }

    pub fn get_user_photo(&self, id: i64) -> Result<String, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let photo: Option<String> = conn
            .query_row("SELECT photo FROM users WHERE id = ?1", params![id], |r| {
                r.get(0)
            })
            .optional()?;
        match photo {
            Some(p) if !p.is_empty() => Ok(p),
            _ => Err(DbError::NotFound("User photo not found".into())),
        }
    }

    pub fn export_backup_bytes(&self) -> Result<Vec<u8>, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_path = std::env::temp_dir().join(format!(
            "library_backup_{}_{}.db",
            std::process::id(),
            nanos
        ));
        let _ = std::fs::remove_file(&tmp_path);
        let tmp_str = tmp_path
            .to_str()
            .ok_or_else(|| DbError::Internal("Invalid temp path".into()))?;
        conn.execute("VACUUM INTO ?1", params![tmp_str])?;
        let bytes = std::fs::read(&tmp_path).map_err(|e| DbError::Internal(e.to_string()));
        let _ = std::fs::remove_file(&tmp_path);
        bytes
    }

    pub fn get_user_by_id(&self, id: i64) -> Result<User, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        query_user_where(&conn, "u.id = ?1", params![id])?
            .ok_or_else(|| DbError::NotFound("User not found".into()))
    }

    pub fn get_user_by_uuid(&self, uuid: &str) -> Result<User, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        query_user_where(&conn, "u.uuid = ?1", params![uuid.trim()])?
            .ok_or_else(|| DbError::NotFound("User with that QR UUID not found".into()))
    }

    pub fn create_user(&self, input: UserInput) -> Result<User, DbError> {
        let uuid = input.uuid.trim().to_string();
        let name = input.name.trim().to_string();
        if uuid.is_empty() || name.is_empty() {
            return Err(DbError::Validation("User UUID and name are required".into()));
        }
        let id = {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            conn.execute(
                "INSERT INTO users (uuid, name, position, department, phone, address, photo, is_active) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    uuid,
                    name,
                    input.position.trim(),
                    input.department.trim(),
                    input.phone.trim(),
                    input.address.trim(),
                    input.photo.trim(),
                    input.is_active as i64
                ],
            )?;
            conn.last_insert_rowid()
        };
        self.get_user_by_id(id)
    }

    pub fn update_user(&self, id: i64, input: UserInput) -> Result<User, DbError> {
        let uuid = input.uuid.trim().to_string();
        let name = input.name.trim().to_string();
        if uuid.is_empty() || name.is_empty() {
            return Err(DbError::Validation("User UUID and name are required".into()));
        }
        {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            let changed = conn.execute(
                "UPDATE users SET uuid = ?1, name = ?2, position = ?3, department = ?4, phone = ?5, address = ?6, photo = ?7, is_active = ?8, updated_at = datetime('now') WHERE id = ?9",
                params![
                    uuid,
                    name,
                    input.position.trim(),
                    input.department.trim(),
                    input.phone.trim(),
                    input.address.trim(),
                    input.photo.trim(),
                    input.is_active as i64,
                    id
                ],
            )?;
            if changed == 0 {
                return Err(DbError::NotFound("User not found".into()));
            }
        }
        self.get_user_by_id(id)
    }

    pub fn replace_user_uuid(&self, id: i64, new_uuid: &str) -> Result<User, DbError> {
        let uuid = new_uuid.trim();
        if uuid.is_empty() {
            return Err(DbError::Validation("New QR UUID is required".into()));
        }
        {
            let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
            let changed = conn.execute(
                "UPDATE users SET uuid = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![uuid, id],
            )?;
            if changed == 0 {
                return Err(DbError::NotFound("User not found".into()));
            }
        }
        self.get_user_by_id(id)
    }

    pub fn delete_user(&self, id: i64) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let changed = conn.execute("DELETE FROM users WHERE id = ?1", params![id])?;
        if changed == 0 {
            return Err(DbError::NotFound("User not found".into()));
        }
        Ok(())
    }

    pub fn record_borrow(&self, book_uuid: &str, user_uuid: &str) -> Result<BorrowRecord, DbError> {
        let b_uuid = book_uuid.trim();
        let u_uuid = user_uuid.trim();
        if b_uuid.is_empty() || u_uuid.is_empty() {
            return Err(DbError::Validation("Both Book QR UUID and User QR UUID are required".into()));
        }

        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let book = query_book_where(&conn, "b.uuid = ?1", params![b_uuid])?
            .ok_or_else(|| DbError::NotFound("Book QR UUID not found".into()))?;
        let user = query_user_where(&conn, "u.uuid = ?1", params![u_uuid])?
            .ok_or_else(|| DbError::NotFound("User QR UUID not found".into()))?;

        if !user.is_active {
            return Err(DbError::Conflict(format!(
                "User \"{}\" is inactive and cannot borrow books",
                user.name
            )));
        }

        if book.is_borrowed {
            return Err(DbError::Conflict(format!(
                "Book \"{}\" is already borrowed and has not been returned yet",
                book.name
            )));
        }

        conn.execute(
            "INSERT INTO borrows (book_id, user_id) VALUES (?1, ?2)",
            params![book.id, user.id],
        )?;
        let id = conn.last_insert_rowid();
        let ts: String = conn.query_row(
            "SELECT borrowed_at FROM borrows WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )?;

        Ok(BorrowRecord {
            id,
            book_id: book.id,
            user_id: user.id,
            book_uuid: book.uuid,
            book_name: book.name,
            user_uuid: user.uuid,
            user_name: user.name,
            timestamp: ts,
        })
    }

    pub fn record_return(&self, book_uuid: &str, user_uuid: &str, is_damaged: bool) -> Result<BorrowRecord, DbError> {
        let b_uuid = book_uuid.trim();
        let u_uuid = user_uuid.trim();
        if b_uuid.is_empty() || u_uuid.is_empty() {
            return Err(DbError::Validation("Both Book QR UUID and User QR UUID are required".into()));
        }

        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let book = query_book_where(&conn, "b.uuid = ?1", params![b_uuid])?
            .ok_or_else(|| DbError::NotFound("Book QR UUID not found".into()))?;
        let user = query_user_where(&conn, "u.uuid = ?1", params![u_uuid])?
            .ok_or_else(|| DbError::NotFound("User QR UUID not found".into()))?;

        let active_for_pair: i64 = conn.query_row(
            "SELECT
                (SELECT COUNT(*) FROM borrows WHERE book_id = ?1 AND user_id = ?2) -
                (SELECT COUNT(*) FROM returns WHERE book_id = ?1 AND user_id = ?2)",
            params![book.id, user.id],
            |r| r.get(0),
        )?;

        if active_for_pair <= 0 {
            return Err(DbError::Conflict(format!(
                "No active borrow found for book \"{}\" by user \"{}\"",
                book.name, user.name
            )));
        }

        conn.execute(
            "INSERT INTO returns (book_id, user_id, is_damaged) VALUES (?1, ?2, ?3)",
            params![book.id, user.id, is_damaged as i64],
        )?;
        let id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE books SET is_damaged = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![is_damaged as i64, book.id],
        )?;
        let ts: String = conn.query_row(
            "SELECT returned_at FROM returns WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )?;

        Ok(BorrowRecord {
            id,
            book_id: book.id,
            user_id: user.id,
            book_uuid: book.uuid,
            book_name: book.name,
            user_uuid: user.uuid,
            user_name: user.name,
            timestamp: ts,
        })
    }

    pub fn analysis_summary(&self) -> Result<AnalysisSummary, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;

        let total_books: i64 = conn.query_row("SELECT COUNT(*) FROM books", [], |r| r.get(0))?;
        let total_users: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
        let total_borrows: i64 = conn.query_row("SELECT COUNT(*) FROM borrows", [], |r| r.get(0))?;
        let total_returns: i64 = conn.query_row("SELECT COUNT(*) FROM returns", [], |r| r.get(0))?;
        let currently_borrowed = (total_borrows - total_returns).max(0);

        let active_borrows = query_active_borrows(&conn, None, None)?;

        let mut stmt_books = conn.prepare(
            "
            SELECT
                b.id, b.uuid, b.name, b.writer,
                (SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) AS borrow_count,
                (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id) AS return_count
            FROM books b
            ORDER BY borrow_count DESC, b.id DESC
            LIMIT 20
            ",
        )?;
        let top_books = stmt_books
            .query_map([], |r| {
                let borrow_count: i64 = r.get(4)?;
                let return_count: i64 = r.get(5)?;
                Ok(BookSummaryRow {
                    book_id: r.get(0)?,
                    uuid: r.get(1)?,
                    name: r.get(2)?,
                    writer: r.get(3)?,
                    borrow_count,
                    return_count,
                    is_borrowed: borrow_count > return_count,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut stmt_users = conn.prepare(
            "
            SELECT
                u.id, u.uuid, u.name, u.position, u.department,
                (SELECT COUNT(*) FROM borrows br WHERE br.user_id = u.id) AS borrow_count,
                (SELECT COUNT(*) FROM returns rt WHERE rt.user_id = u.id) AS return_count
            FROM users u
            ORDER BY borrow_count DESC, u.id DESC
            LIMIT 20
            ",
        )?;
        let top_users = stmt_users
            .query_map([], |r| {
                let borrow_count: i64 = r.get(5)?;
                let return_count: i64 = r.get(6)?;
                Ok(UserSummaryRow {
                    user_id: r.get(0)?,
                    uuid: r.get(1)?,
                    name: r.get(2)?,
                    position: r.get(3)?,
                    department: r.get(4)?,
                    borrow_count,
                    return_count,
                    currently_borrowed: (borrow_count - return_count).max(0),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let recent_activity = query_activity(&conn, None, None, 30)?;

        Ok(AnalysisSummary {
            total_books,
            total_users,
            total_borrows,
            total_returns,
            currently_borrowed,
            active_borrows,
            top_books,
            top_users,
            recent_activity,
        })
    }

    pub fn analysis_users(&self) -> Result<Vec<UserSummaryRow>, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let mut stmt = conn.prepare(
            "
            SELECT
                u.id, u.uuid, u.name, u.position, u.department,
                (SELECT COUNT(*) FROM borrows br WHERE br.user_id = u.id) AS borrow_count,
                (SELECT COUNT(*) FROM returns rt WHERE rt.user_id = u.id) AS return_count
            FROM users u
            ORDER BY borrow_count DESC, u.name ASC
            ",
        )?;
        let rows = stmt
            .query_map([], |r| {
                let borrow_count: i64 = r.get(5)?;
                let return_count: i64 = r.get(6)?;
                Ok(UserSummaryRow {
                    user_id: r.get(0)?,
                    uuid: r.get(1)?,
                    name: r.get(2)?,
                    position: r.get(3)?,
                    department: r.get(4)?,
                    borrow_count,
                    return_count,
                    currently_borrowed: (borrow_count - return_count).max(0),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn analysis_user_detail(&self, user_id: i64) -> Result<UserAnalysisDetail, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let user = query_user_where(&conn, "u.id = ?1", params![user_id])?
            .ok_or_else(|| DbError::NotFound("User not found".into()))?;

        let borrow_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM borrows WHERE user_id = ?1",
            params![user_id],
            |r| r.get(0),
        )?;
        let return_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM returns WHERE user_id = ?1",
            params![user_id],
            |r| r.get(0),
        )?;
        let current_books = query_active_borrows(&conn, None, Some(user_id))?;
        let history = query_activity(&conn, None, Some(user_id), 100)?;

        Ok(UserAnalysisDetail {
            user,
            borrow_count,
            return_count,
            currently_borrowed_count: (borrow_count - return_count).max(0),
            current_books,
            history,
        })
    }

    pub fn analysis_books(&self) -> Result<Vec<BookSummaryRow>, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let mut stmt = conn.prepare(
            "
            SELECT
                b.id, b.uuid, b.name, b.writer,
                (SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) AS borrow_count,
                (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id) AS return_count
            FROM books b
            ORDER BY borrow_count DESC, b.name ASC
            ",
        )?;
        let rows = stmt
            .query_map([], |r| {
                let borrow_count: i64 = r.get(4)?;
                let return_count: i64 = r.get(5)?;
                Ok(BookSummaryRow {
                    book_id: r.get(0)?,
                    uuid: r.get(1)?,
                    name: r.get(2)?,
                    writer: r.get(3)?,
                    borrow_count,
                    return_count,
                    is_borrowed: borrow_count > return_count,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn analysis_book_detail(&self, book_id: i64) -> Result<BookAnalysisDetail, DbError> {
        let conn = self.conn.lock().map_err(|e| DbError::Internal(e.to_string()))?;
        let book = query_book_where(&conn, "b.id = ?1", params![book_id])?
            .ok_or_else(|| DbError::NotFound("Book not found".into()))?;

        let borrow_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM borrows WHERE book_id = ?1",
            params![book_id],
            |r| r.get(0),
        )?;
        let return_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM returns WHERE book_id = ?1",
            params![book_id],
            |r| r.get(0),
        )?;
        let mut holders = query_active_borrows(&conn, Some(book_id), None)?;
        let current_holder = holders.pop();
        let history = query_activity(&conn, Some(book_id), None, 100)?;

        Ok(BookAnalysisDetail {
            book,
            borrow_count,
            return_count,
            current_holder,
            history,
        })
    }
}

fn ensure_column(conn: &Connection, table: &str, column: &str, col_def: &str) -> Result<(), DbError> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !cols.iter().any(|c| c == column) {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {col_def}"),
            [],
        )?;
    }
    Ok(())
}

fn map_book_row(r: &rusqlite::Row) -> rusqlite::Result<Book> {
    let has_photo_int: i64 = r.get(8)?;
    let is_damaged_int: i64 = r.get(9)?;
    Ok(Book {
        id: r.get(0)?,
        uuid: r.get(1)?,
        name: r.get(2)?,
        writer: r.get(3)?,
        edition: r.get(4)?,
        year: r.get(5)?,
        pages: r.get(6)?,
        cover_photo: r.get(7)?,
        has_photo: has_photo_int != 0,
        is_damaged: is_damaged_int != 0,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        is_borrowed: r.get(12)?,
        borrowed_days: r.get(13)?,
    })
}

fn map_user_row(r: &rusqlite::Row) -> rusqlite::Result<User> {
    let has_photo_int: i64 = r.get(8)?;
    let is_active_int: i64 = r.get(9)?;
    Ok(User {
        id: r.get(0)?,
        uuid: r.get(1)?,
        name: r.get(2)?,
        position: r.get(3)?,
        department: r.get(4)?,
        phone: r.get(5)?,
        address: r.get(6)?,
        photo: r.get(7)?,
        has_photo: has_photo_int != 0,
        is_active: is_active_int != 0,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        active_borrows: r.get(12)?,
    })
}

fn query_book_where<P: rusqlite::Params>(
    conn: &Connection,
    where_clause: &str,
    params: P,
) -> Result<Option<Book>, DbError> {
    let sql = format!(
        "
        SELECT
            b.id, b.uuid, b.name, b.writer, b.edition, b.year, b.pages, b.cover_photo,
            (length(b.cover_photo) > 0) AS has_photo,
            b.is_damaged, b.created_at, b.updated_at,
            ((SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) -
             (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id)) > 0 AS is_borrowed,
            CASE
                WHEN ((SELECT COUNT(*) FROM borrows br WHERE br.book_id = b.id) -
                      (SELECT COUNT(*) FROM returns rt WHERE rt.book_id = b.id)) > 0
                THEN MAX(0, CAST(julianday('now') - julianday((SELECT MAX(br2.borrowed_at) FROM borrows br2 WHERE br2.book_id = b.id)) AS INTEGER))
                ELSE NULL
            END AS borrowed_days
        FROM books b
        WHERE {where_clause}
        LIMIT 1
        "
    );
    Ok(conn.query_row(&sql, params, map_book_row).optional()?)
}

fn query_user_where<P: rusqlite::Params>(
    conn: &Connection,
    where_clause: &str,
    params: P,
) -> Result<Option<User>, DbError> {
    let sql = format!(
        "
        SELECT
            u.id, u.uuid, u.name, u.position, u.department, u.phone, u.address, u.photo,
            (length(u.photo) > 0) AS has_photo,
            u.is_active, u.created_at, u.updated_at,
            ((SELECT COUNT(*) FROM borrows br WHERE br.user_id = u.id) -
             (SELECT COUNT(*) FROM returns rt WHERE rt.user_id = u.id)) AS active_borrows
        FROM users u
        WHERE {where_clause}
        LIMIT 1
        "
    );
    Ok(conn.query_row(&sql, params, map_user_row).optional()?)
}

fn query_active_borrows(
    conn: &Connection,
    book_id: Option<i64>,
    user_id: Option<i64>,
) -> Result<Vec<ActiveBorrow>, DbError> {
    let sql = "
        SELECT
            b.id, b.uuid, b.name, b.writer,
            u.id, u.uuid, u.name, u.department,
            MAX(br.borrowed_at) AS last_borrowed_at
        FROM borrows br
        JOIN books b ON b.id = br.book_id
        JOIN users u ON u.id = br.user_id
        WHERE (?1 IS NULL OR br.book_id = ?1)
          AND (?2 IS NULL OR br.user_id = ?2)
        GROUP BY br.book_id, br.user_id
        HAVING COUNT(*) > (
            SELECT COUNT(*) FROM returns rt
            WHERE rt.book_id = br.book_id AND rt.user_id = br.user_id
        )
        ORDER BY last_borrowed_at DESC
    ";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt
        .query_map(params![book_id, user_id], |r| {
            Ok(ActiveBorrow {
                book_id: r.get(0)?,
                book_uuid: r.get(1)?,
                book_name: r.get(2)?,
                writer: r.get(3)?,
                user_id: r.get(4)?,
                user_uuid: r.get(5)?,
                user_name: r.get(6)?,
                department: r.get(7)?,
                borrowed_at: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn query_activity(
    conn: &Connection,
    book_id: Option<i64>,
    user_id: Option<i64>,
    limit: i64,
) -> Result<Vec<ActivityItem>, DbError> {
    let sql = "
        SELECT kind, id, book_id, book_name, user_id, user_name, ts FROM (
            SELECT 'borrow' AS kind, br.id, br.book_id, b.name AS book_name, br.user_id, u.name AS user_name, br.borrowed_at AS ts
            FROM borrows br
            JOIN books b ON b.id = br.book_id
            JOIN users u ON u.id = br.user_id
            WHERE (?1 IS NULL OR br.book_id = ?1) AND (?2 IS NULL OR br.user_id = ?2)
            UNION ALL
            SELECT 'return' AS kind, rt.id, rt.book_id, b.name AS book_name, rt.user_id, u.name AS user_name, rt.returned_at AS ts
            FROM returns rt
            JOIN books b ON b.id = rt.book_id
            JOIN users u ON u.id = rt.user_id
            WHERE (?1 IS NULL OR rt.book_id = ?1) AND (?2 IS NULL OR rt.user_id = ?2)
        )
        ORDER BY ts DESC, id DESC
        LIMIT ?3
    ";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt
        .query_map(params![book_id, user_id, limit], |r| {
            Ok(ActivityItem {
                kind: r.get(0)?,
                id: r.get(1)?,
                book_id: r.get(2)?,
                book_name: r.get(3)?,
                user_id: r.get(4)?,
                user_name: r.get(5)?,
                timestamp: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn book_user_borrow_return_and_analysis() {
        let db = Database::open(":memory:").expect("open in-memory db");

        let b1 = db
            .create_book(BookInput {
                uuid: "QR-BOOK-001".into(),
                name: "မြန်မာ့သမိုင်း".into(),
                writer: "ဒေါက်တာသန်းထွန်း".into(),
                edition: "1st".into(),
                year: Some(2020),
                pages: Some(320),
                cover_photo: String::new(),
                is_damaged: false,
            })
            .unwrap();
        assert_eq!(b1.uuid, "QR-BOOK-001");
        assert!(!b1.is_borrowed);
        assert!(!b1.is_damaged);

        let u1 = db
            .create_user(UserInput {
                uuid: "QR-USER-001".into(),
                name: "အောင်အောင်".into(),
                position: "Staff".into(),
                department: "IT".into(),
                phone: "091234567".into(),
                address: "Yangon".into(),
                photo: String::new(),
                is_active: true,
            })
            .unwrap();
        assert!(u1.is_active);
        assert_eq!(u1.uuid, "QR-USER-001");

        // Replace UUID
        let b1 = db.replace_book_uuid(b1.id, "QR-BOOK-NEW").unwrap();
        assert_eq!(b1.uuid, "QR-BOOK-NEW");

        // Borrow using QR UUIDs -> saves book_id and user_id
        let br = db.record_borrow("QR-BOOK-NEW", "QR-USER-001").unwrap();
        assert_eq!(br.book_id, b1.id);
        assert_eq!(br.user_id, u1.id);

        // Double borrow should conflict
        assert!(matches!(
            db.record_borrow("QR-BOOK-NEW", "QR-USER-001"),
            Err(DbError::Conflict(_))
        ));

        let summary = db.analysis_summary().unwrap();
        assert_eq!(summary.total_books, 1);
        assert_eq!(summary.total_users, 1);
        assert_eq!(summary.total_borrows, 1);
        assert_eq!(summary.total_returns, 0);
        assert_eq!(summary.currently_borrowed, 1);

        // Return using QR UUIDs (mark damaged)
        let rt = db.record_return("QR-BOOK-NEW", "QR-USER-001", true).unwrap();
        assert_eq!(rt.book_id, b1.id);
        assert_eq!(rt.user_id, u1.id);
        assert!(db.get_book_by_id(b1.id).unwrap().is_damaged);
        assert_eq!(db.list_books(None, Some("damaged"), 20, 0).unwrap().items.len(), 1);
        assert_eq!(db.list_users(None, 20, 0).unwrap().total, 1);

        let summary2 = db.analysis_summary().unwrap();
        assert_eq!(summary2.currently_borrowed, 0);
        assert_eq!(summary2.total_returns, 1);

        let user_detail = db.analysis_user_detail(u1.id).unwrap();
        assert_eq!(user_detail.borrow_count, 1);
        assert_eq!(user_detail.return_count, 1);
        assert_eq!(user_detail.history.len(), 2);

        let book_detail = db.analysis_book_detail(b1.id).unwrap();
        assert_eq!(book_detail.borrow_count, 1);
        assert_eq!(book_detail.return_count, 1);
        assert!(book_detail.current_holder.is_none());

        let backup = db.export_backup_bytes().unwrap();
        assert!(backup.starts_with(b"SQLite format 3\0"));
    }
}
