# Security & 100% Offline Rules

- **Offline first:** Bundle `@fontsource/cairo` locally (no runtime dependency on Google Fonts CDN for the final Tauri app).
- **Local storage paths:** Store SQLite DB, WebP avatars (`avatars/`), and backups (`backups/`) inside Tauri's `app_data_dir` (never hardcode OS user paths).
- **Encrypted backups (`.qaid`):**
  - Algorithm: `AES-256-GCM` with random 96-bit nonce and key derived via `PBKDF2-HMAC-SHA256` (or `Argon2id`) + random 16-byte salt.
  - Integrity: Verify `SHA-256` checksum of the plaintext SQLite/JSON payload before replacing the active database.
  - Safety snapshot: Always copy active DB to `qouffa_aid.db.safety_backup` **before** restore or factory reset.
  - Atomic restore: Close/replace DB cleanly using a temp file and rollback on any failure.
- **Image handling:** Strip EXIF metadata implicitly by re-encoding cropped `1:1` avatars to `WebP` (max `300x300` px).
