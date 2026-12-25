# Architecture & Command Contract

## Folder Structure
```text
qouffa-aid/
├── index.html
├── package.json
├── vite.config.js
├── tailwind.config.js
├── postcss.config.js
├── src/
│   ├── main.js
│   ├── style.css
│   ├── App.vue
│   ├── stores/
│   │   ├── appStore.js          # active view, splash state, toast helpers
│   │   ├── settingsStore.js     # association identity & logo
│   │   ├── seasonsStore.js      # seasons CRUD & migration
│   │   ├── socialCasesStore.js  # social cases & priority weights
│   │   └── familiesStore.js     # beneficiaries CRUD, filters, bulk, scoring, stats
│   ├── views/
│   │   ├── DashboardView.vue
│   │   ├── FamiliesView.vue
│   │   ├── SocialCasesView.vue
│   │   ├── SeasonsView.vue
│   │   ├── ReportsView.vue
│   │   ├── BackupView.vue
│   │   └── SettingsView.vue
│   ├── components/
│   │   ├── Sidebar.vue
│   │   ├── HeaderBar.vue
│   │   ├── FamilyFormModal.vue
│   │   ├── AvatarCropModal.vue
│   │   ├── ImportExcelModal.vue
│   │   ├── GapReportModal.vue
│   │   ├── HelpCenterModal.vue
│   │   ├── DeveloperModal.vue
│   │   └── print/
│   │       ├── FamilyFormPrint.vue
│   │       ├── DistributionRegisterPrint.vue
│   │       └── SummaryReportPrint.vue
│   └── utils/
│       ├── scoring.js           # single source of truth matching docs/SCORING_SYSTEM.md
│       └── excel.js             # exceljs templates + parser
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json          # Tauri v2 schema
    ├── capabilities/
    │   └── default.json
    └── src/
        ├── main.rs
        ├── lib.rs               # command registration & app state
        ├── db.rs                # SQLite init, migrations, transactions
        ├── crypto.rs            # AES-256-GCM + SHA-256 + .qaid backup format
        └── commands/
            ├── settings.rs
            ├── seasons.rs
            ├── social_cases.rs
            ├── families.rs
            ├── backup.rs
            └── media.rs         # save/load/delete WebP avatars
```

## Tauri v2 Command Contract (Rust ↔ Vue)
- `close_splashscreen()` → hides/closes splash window and shows main window
- **Settings:** `get_settings()`, `update_settings(payload)`
- **Seasons:** `list_seasons()`, `create_season(name, year, migrate_from_id?)`, `delete_season(id)`
- **Social Cases:** `list_social_cases()`, `upsert_social_case(payload)`, `delete_social_case(id)`
- **Families:**
  - `list_families(season_id)` → returns families with attached `case_ids: Vec<String>`
  - `upsert_family(payload)` → validates duplicate `serial` / `nid` in same season
  - `delete_family(id)`
  - `bulk_update_status(ids, status, delivered_at?)`
  - `bulk_import_families(season_id, rows)` → transactional import
  - `check_serial_gaps(season_id)` → `{ missing: Vec<i64>, duplicates: Vec<i64> }`
  - `renumber_serials(season_id)` → transactional `1..N`
- **Media:** `save_avatar(family_id, webp_bytes)`, `get_avatar_base64(filename)`, `delete_avatar(filename)`
- **Backup:** `export_backup(dest_path, password?)`, `import_backup(src_path, password?)`, `restore_safety_backup()`, `factory_reset()`
