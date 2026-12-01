# Library Manager (MMLibraryManager)

Standalone Rust web application with an embedded mobile-first PWA frontend (English & Burmese) and bundled SQLite database.

## Features
- Admin login using credentials from `.env`
- Embedded mobile-first PWA (`manifest.json`, service worker, `#` hash routing)
- QR code scanning for books and users (replaceable QR UUIDs)
- Compressed camera & file photo uploads for book covers and user photos
- Borrow & Return tracking with damage status and confirmation modals
- Book filters (`All`, `Not Returned` sorted by days out, `Damaged`) and User `Active` / `Inactive` status
- Summary, per-user, and per-book analysis

## Quick Start
1. Copy `.env.example` to `.env` and set your admin credentials:
   ```bash
   cp .env.example .env
   ```
2. Run the standalone release binary:
   ```bash
   ./release/library-manager
   ```
   Or build from source:
   ```bash
   cargo build --release
   ./target/release/library-manager
   ```
3. Open `http://127.0.0.1:8080` in your browser.
