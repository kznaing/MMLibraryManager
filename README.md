# Library Manager (MMLibraryManager)

Standalone Rust web application with an embedded mobile-first PWA frontend (English & Burmese) and bundled SQLite database.

## Features
- Admin login using credentials from `.env` (`ADMIN_USERNAME` and salted `ADMIN_PASSWORD_HASH`)
- Embedded mobile-first PWA (`manifest.json`, service worker, `#` hash routing)
- QR code scanning for books and users (replaceable QR UUIDs)
- Compressed camera & file photo uploads for book covers and user photos
- Borrow & Return tracking with damage status and confirmation modals
- Book filters (`All`, `Not Returned` sorted by days out, `Damaged`) and User `Active` / `Inactive` status
- Summary, per-user, and per-book analysis

## Quick Start
1. Copy `.env.example` to `.env`:
   ```bash
   cp .env.example .env
   ```
2. Generate a salted password hash and put it in `.env` as `ADMIN_PASSWORD_HASH`:
   ```bash
   ./release/library-manager --hash-password
   ```
   Or pass the password as an argument:
   ```bash
   ./release/library-manager --hash-password 'your-strong-password'
   ```
   Alternatively, generate `salt$sha256_hex` (`SHA256("<salt>:<password>")`) with `sha256sum`:
   ```bash
   SALT=$(openssl rand -hex 8)
   HASH=$(printf '%s:%s' "$SALT" 'your-strong-password' | sha256sum | awk '{print $1}')
   echo "ADMIN_PASSWORD_HASH=${SALT}\$${HASH}"
   ```
3. Run the standalone release binary:
   ```bash
   ./release/library-manager
   ```
   Or build from source:
   ```bash
   cargo build --release
   ./target/release/library-manager
   ```
4. Open `http://127.0.0.1:8080` in your browser.

## Running as a System Service (systemd)
1. Place the binary and `.env` in a dedicated directory (e.g. `/opt/library-manager`):
   ```bash
   sudo mkdir -p /opt/library-manager
   sudo cp release/library-manager /opt/library-manager/
   sudo cp .env /opt/library-manager/
   sudo chown -R www-data:www-data /opt/library-manager
   ```
2. Create `/etc/systemd/system/library-manager.service`:
   ```ini
   [Unit]
   Description=Library Manager Web Service
   After=network.target

   [Service]
   Type=simple
   User=www-data
   Group=www-data
   WorkingDirectory=/opt/library-manager
   ExecStart=/opt/library-manager/library-manager
   Restart=on-failure
   RestartSec=5

   [Install]
   WantedBy=multi-user.target
   ```
3. Enable and start the service:
   ```bash
   sudo systemctl daemon-reload
   sudo systemctl enable --now library-manager
   ```
4. Check status and logs:
   ```bash
   sudo systemctl status library-manager
   sudo journalctl -u library-manager -f
   ```
