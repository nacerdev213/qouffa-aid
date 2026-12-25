---
name: sqlite-schema
description: Safe SQLite setup, migrations, duplicate checks, and serial gap detection for qouffa-aid.
---
# SQLite Schema & Operations

- Source of truth: `docs/DATABASE_SCHEMA.sql`.
- Enable `PRAGMA foreign_keys = ON;` and `PRAGMA journal_mode = WAL;` on connection open.
- **Duplicate checks (per active season):**
  1. Unique `serial` within the same `season_id`.
  2. Warn/block duplicate non-empty `nid` (national ID) within the same `season_id`.
- **Gap detection & renumbering:**
  - Gaps = missing integers in `1..max(serial)` for the active `season_id`.
  - Renumber = inside a transaction, assign `1..N` ordered by current `serial ASC, id ASC`.
  - Note: Temporarily offset or disable conflict during renumber (e.g., set negative temp serials then `1..N`) so the `UNIQUE(season_id, serial)` constraint never fails mid-update.
- **Season migration:**
  - Copy all active-season `families` (plus their `family_cases` links) into the new `season_id` inside one transaction.
  - Reset `distribution_status` to `'pending'` and clear `delivered_at` / `delivered_to`.
