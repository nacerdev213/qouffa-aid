# Qouffa Aid — AI Agent Root Rules

> **Always read this file first.** Keep responses and edits minimal, scoped strictly to the requested phase.

## Project Identity
- **Name:** منظومة تسيير توزيع قفة رمضان (`qouffa-aid`)
- **Purpose:** 100% Offline Desktop App for Algerian charities to organize beneficiary family files, calculate priority/eligibility scores, divide recipients into priority categories, track distribution status across seasons, import/export Excel, print A4 forms, and view distribution statistics.
- **Inspiration:** Architectural counterpart of `mahfedha-aid` (schoolbag distribution), adapted strictly for Ramadan distribution **organization**.
- **Stack:** **Tauri v2** + **Rust** (`rusqlite`) + **SQLite** + **Vue 3** (`<script setup>`) + **Pinia** + **Vite** + **Tailwind CSS v3** + **Cairo (RTL)** + **SweetAlert2** + **Cropper.js** + **ExcelJS / xlsx** + **AES-256-GCM + SHA-256**.

## Strict Scope Guardrails (NO HALLUCINATION)
1. **NO Inventory / Stock Management.** Do NOT create tables, views, or logic for food stock quantities, recipes, suppliers, or donors.
2. **NO Online / Cloud Features.** 100% local SQLite offline desktop app. No remote APIs, no auth servers, no telemetry.
3. **Tauri v2 ONLY.** Never use Tauri v1 APIs (`@tauri-apps/api/tauri`, `tauri.allowlist`). See `.agent/skills/tauri-v2-rust/SKILL.md`.
4. **Arabic RTL ONLY.** All UI labels, alerts, Excel headers, and printouts must be in Arabic (`dir="rtl"`, `lang="ar"`) with `Cairo` font.
5. **Single Source of Truth.** Follow `docs/DATABASE_SCHEMA.sql` and `docs/ARCHITECTURE.md` verbatim. Do not invent columns, rename tables, or add unrequested features.

## Token-Saving Workflow
- Load **only** the skill/doc relevant to the current phase:
  - Phase execution → `.agent/skills/phase-executor/SKILL.md`
  - Rust / Tauri v2 commands → `.agent/skills/tauri-v2-rust/SKILL.md`
  - SQLite queries & migrations → `.agent/skills/sqlite-schema/SKILL.md`
  - UI / Tailwind / RTL / Charts → `.agent/skills/vue-pinia-rtl-ui/SKILL.md` + `docs/DESIGN_SYSTEM.md`
  - Priority scoring & tiers → `docs/SCORING_SYSTEM.md`
  - Excel templates & import → `.agent/skills/excel-io/SKILL.md`
  - A4 printing → `.agent/skills/a4-print-arabic/SKILL.md`
- Edit files minimally. Never rewrite unchanged files. Never dump full files in chat summaries.
