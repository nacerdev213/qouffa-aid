# Project Context — منظومة تسيير توزيع قفة رمضان (`qouffa-aid`)

## Goal
Build a lightweight, 100% offline desktop application (Windows 10/11 via **Tauri v2**) for Algerian charitable associations to organize Ramadan food basket beneficiary files, score and categorize families by eligibility/priority, manage seasonal campaigns, track distribution progress, and print official A4 documents.

## Core In-Scope Features
1. **Splash Screen (Office-style):** Smooth startup screen, draggable (`data-tauri-drag-region`), dismissible (`✕` / `Esc`) without closing the app.
2. **Association Identity (`settings`):** Name, license number, wilaya/commune, phone, email, address, custom logo (shown in app + all printouts).
3. **Seasons (`seasons`):** Multi-year Ramadan campaigns + one-click migration of families to a new season (resets delivery status to `pending`).
4. **Beneficiary Family Files (`families`):** Serial number, full name, national ID (`nid`), phone, neighborhood/zone, family size (`members`), monthly income (`income`), notes, `1:1` cropped `WebP` avatar, duplicate detection, and serial gap detection/renumbering.
5. **Social Cases & Priority Scoring (`social_cases`, `family_cases`):** Customizable weights/points per social case + automatic score calculation + tier/category classification (`حرجة`, `عالية`, `متوسطة`, `عادية`).
6. **Distribution Management:** Status (`pending`, `delivered`, `postponed`, `rejected`), delivery date, recipient name/note, bulk status updates, and fast multi-criteria filtering/sorting.
7. **Live Dashboard & Statistics:** KPI cards, progress bar, distribution by priority category, distribution by neighborhood, completion rate.
8. **Smart Excel Import / Export:** RTL `.xlsx` templates with Data Validation dropdowns, preview + duplicate check on import, filtered export.
9. **Official A4 Printing:** Individual family form, batch distribution register (`محضر التسليم`), priority-only list, and statistical summary report.
10. **Encrypted Backups (`.qaid`):** `AES-256-GCM` + `SHA-256` integrity check, automatic `.safety_backup` before restore, and safe factory reset.
11. **Interactive Help Center (`F1`):** Searchable Arabic user guide + ink-saving print mode + developer support dialog.

## Explicit NON-GOALS (DO NOT BUILD)
- ❌ **NO inventory or stock quantities** (no food items, no oil/sugar/semolina counts, no shortages/surpluses).
- ❌ **NO basket recipes/BOM**.
- ❌ **NO donor / supplier / accounting / cashbox modules**.
- ❌ **NO cloud sync, user logins, or remote web servers** (100% local single-machine offline app).
