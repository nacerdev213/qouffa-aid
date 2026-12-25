# 7-Phase Build Roadmap

Check off phases as each is verified (`npm run build` / `cargo check`).

- [x] **Phase 1 — Scaffold & UI Shell (Tauri v2 + Vue 3 + Tailwind RTL)**
  - Create Tauri v2 + Vite + Vue 3 + Pinia + Tailwind v3 + `@fontsource/cairo` + `lucide-vue-next` + `sweetalert2`.
  - Apply `docs/DESIGN_SYSTEM.md`, splash screen (dismissible via `✕`/`Esc`), sidebar, header, empty view stubs, and org settings UI.
- [x] **Phase 2 — SQLite Layer & Families CRUD**
  - Implement `src-tauri/src/db.rs` using `docs/DATABASE_SCHEMA.sql`.
  - Implement `families`, `seasons`, `settings` commands + duplicate checks + serial gap detection & `1..N` renumbering.
  - Wire `FamiliesView.vue` with search, filters, sorting, add/edit/delete, and bulk status updates.
- [x] **Phase 3 — Social Cases, Priority Scoring & WebP Avatars**
  - Implement `SocialCasesView.vue` (live points recalculation).
  - Implement `src/utils/scoring.js` matching `docs/SCORING_SYSTEM.md`.
  - Add `AvatarCropModal.vue` (`cropperjs` 1:1 crop + clipboard paste + `WebP` save via Rust `media.rs`).
- [x] **Phase 4 — Live Distribution Dashboard & Statistics**
  - Build `DashboardView.vue` with KPI cards, distribution progress bar, and `Chart.js` charts (by priority category, by delivery status, by neighborhood).
  - Add top-priority pending families quick list.
- [x] **Phase 5 — Multi-Season Migration & Smart Excel IO**
  - Complete `SeasonsView.vue` with one-click family migration (resetting delivery statuses).
  - Build `src/utils/excel.js` + `ImportExcelModal.vue` (RTL `.xlsx` templates with Data Validation dropdowns, preview, duplicate warning, transactional import, filtered export).
- [x] **Phase 6 — Official A4 Printing & Encrypted Backups**
  - Build `FamilyFormPrint.vue`, `DistributionRegisterPrint.vue`, `SummaryReportPrint.vue` (ink-saving A4 RTL).
  - Implement `src-tauri/src/crypto.rs` (`AES-256-GCM` + `SHA-256` `.qaid` backups), automatic `.safety_backup`, atomic restore, and safe factory reset.
- [x] **Phase 7 — Help Center (F1), Developer Dialog & Release Build**
  - Build searchable `HelpCenterModal.vue` (`F1`) with print mode and `DeveloperModal.vue`.
  - Run full end-to-end verification and configure Tauri v2 Windows installer (`NSIS` / `MSI`).
