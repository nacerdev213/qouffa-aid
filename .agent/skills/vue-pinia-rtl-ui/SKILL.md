---
name: vue-pinia-rtl-ui
description: Arabic RTL Vue 3 + Pinia + Tailwind UI/UX conventions matching the approved design system.
---
# Vue 3 + Pinia + RTL UI Rules

- Always consult `docs/DESIGN_SYSTEM.md` for exact colors, spacing, and typography.
- Root `<html lang="ar" dir="rtl">` and body font `Cairo`.
- Layout shell: Fixed right sidebar (`w-64`, `bg-brand-900` `#064e3b`) + sticky top header + fluid `main` content (`bg-slate-50`). Collapse sidebar cleanly on narrow screens (`lg:`).
- Primary actions use `bg-brand-700 hover:bg-brand-800` with white text; active nav item uses `bg-gold-500 text-brand-900`.
- Status & Priority badges must be pill-shaped with soft background, crisp border, and dark readable text (see `docs/SCORING_SYSTEM.md`).
- Charts (`Chart.js`): always wrap `<canvas>` in a fixed-height container (`relative h-64`) with `maintainAspectRatio: false`.
- Tables: horizontal scroll wrapper (`overflow-x-auto`), sticky/clean header, compact padding (`p-3`), row selection checkboxes + bulk action bar.
