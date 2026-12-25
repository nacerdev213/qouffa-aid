---
name: excel-io
description: Arabic RTL Excel/CSV templates with Data Validation dropdowns and safe import preview.
---
# Excel Import / Export Rules

- **Export:** Use `exceljs` for styled `.xlsx` (with `ws.views = [{ rightToLeft: true }]`, bold Emerald header row, auto column widths, Cairo/Arial readable fonts). Also allow CSV UTF-8 with BOM (`﻿`) if requested.
- **Import template:** Generate an `.xlsx` workbook with Excel **Data Validation** dropdowns populated from the live database:
  - Social cases / priority category hint
  - Distribution status (`قيد الانتظار`, `تم التسليم`, `مؤجل`, `مرفوض`)
  - Neighborhoods (optional list)
- **Import flow:**
  1. Parse workbook client-side (`exceljs` or `xlsx`).
  2. Show preview table highlighting valid rows, duplicate `serial`/`nid` rows, and invalid rows.
  3. Let user confirm importing only valid rows; send batch inside one Rust SQLite transaction.
