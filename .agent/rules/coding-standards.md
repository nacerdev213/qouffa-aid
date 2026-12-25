# Coding Standards

## Frontend (Vue 3 + Pinia + Tailwind)
- Use `<script setup>` (Composition API) exclusively. No Options API.
- Centralize state in Pinia stores (`src/stores/`). Components never call `invoke()` directly if a store action covers it.
- Always guard division by zero, `null`/`undefined` fields, and empty arrays in stats/charts.
- Never use browser `alert()`, `confirm()`, or `prompt()`. Use `SweetAlert2` (Arabic RTL buttons) or in-app modals.
- Always escape/bind user strings with Vue interpolation `{{ }}`. Never use `v-html` with untrusted input.
- Keep components focused (`< 300` lines when practical).

## Backend (Rust + Tauri v2)
- Use parameterized SQL queries (`rusqlite::params![]`) for every query. Zero string concatenation in SQL.
- Return `Result<T, String>` from Tauri commands with clear Arabic/diagnostic error messages.
- Use transactions (`conn.transaction()`) for bulk operations: CSV/Excel import, season migration, serial renumbering, atomic restore.
- Never panic (`.unwrap()`) on user input, file IO, or DB results in commands; propagate errors cleanly with `?` and `.map_err(...)`.

## Verification Before Ending a Phase
- Run `npm run build` (and `cargo check` inside `src-tauri/` when Rust code changed).
- Report only: files created/edited, command verification status, and any manual test steps.
