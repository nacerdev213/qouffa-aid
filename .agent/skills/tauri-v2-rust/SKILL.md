---
name: tauri-v2-rust
description: Strict Tauri v2 conventions to prevent mixing Tauri v1 APIs.
---
# Tauri v2 + Rust Rules

## Critical v2 vs v1 Differences (DO NOT MIX)
- JS invoke import:
  - **CORRECT (v2):** `import { invoke } from '@tauri-apps/api/core';`
  - **WRONG (v1):** `import { invoke } from '@tauri-apps/api/tauri';`
- Config file `src-tauri/tauri.conf.json`:
  - Uses v2 schema: `productName`, `version`, `identifier`, `build`, `app.windows[]`, `app.security`, `bundle`.
  - **NO** `tauri.allowlist` block (removed in v2). Permissions live in `src-tauri/capabilities/default.json`.
- Official plugins (only add if needed):
  - `tauri-plugin-dialog` (open/save native file dialogs)
  - `tauri-plugin-fs` (read/write chosen backup/export files)
  - `tauri-plugin-shell` or `tauri-plugin-opener` (open external contact links)
- Window dragging (Splash screen): use `data-tauri-drag-region` attribute and enable `core:window:allow-start-dragging` in capabilities.
- Splash screen: configure two windows (`splash` frameless transparent/rounded, `main` hidden initially) or show `splash` while `main` initializes, then call `close_splashscreen` command (allowing user to dismiss immediately via `✕` or `Esc` without closing the app).
- Database layer: prefer `rusqlite` (with `bundled` feature) inside Rust commands for maximum control, transactions, and atomic backups.
