# Design System (Approved UI/UX)

Based on the approved prototype UI (`qouffa_ramadan_aid.html`):

## Color Palette (Tailwind Config)
- **Brand Emerald (`brand`):**
  - `50`: `#ecfdf5` | `100`: `#d1fae5` | `500`: `#10b981` | `600`: `#059669`
  - `700`: `#047857` (primary buttons) | `800`: `#065f46` (hover) | `900`: `#064e3b` (sidebar & modal headers)
- **Accent Gold (`gold`):**
  - `50`: `#fffbeb` | `100`: `#fef3c7` | `400`: `#fbbf24` | `500`: `#f59e0b` (active nav item) | `600`: `#d97706` | `700`: `#b45309`
- **Neutrals:** Page background `#f8fafc` (`bg-slate-50`), cards `#ffffff` with `border-slate-200`, body text `#0f172a` (`text-slate-900`), muted `#64748b`.

## Typography & Direction
- Direction: `dir="rtl"`, `lang="ar"`.
- Font: `Cairo` (bundled via `@fontsource/cairo` in Tauri app; fallback: `'Tajawal', 'Segoe UI', Tahoma, sans-serif`).
- Sizes: Page title `text-lg font-bold`, section title `text-sm font-bold`, table/body `text-xs sm:text-sm`, badges `text-[11px] font-semibold`.

## Core Layout Pattern
- **Splash Screen:** Gradient `from-brand-900 via-brand-800 to-brand-700`, gold emblem, rounded-2xl, progress bar, `✕` close button & `Esc` support.
- **Sidebar (`w-64`, right-docked):** Org logo/name header + active season dropdown + navigation buttons + bottom Help (`F1`) button.
- **Top Header Bar:** Sticky white bar with view title/subtitle on right, secondary `فحص الفجوات` button + primary `إضافة أسرة` button on left.
- **Cards & Tables:** `rounded-xl border border-slate-200 bg-white shadow-sm`, KPI cards with tinted icon square (`w-10 h-10 rounded-lg`).
