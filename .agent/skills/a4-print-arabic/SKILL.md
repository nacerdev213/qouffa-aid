---
name: a4-print-arabic
description: Ink-saving A4 RTL print layouts for individual family forms, distribution registers, and stats reports.
---
# A4 Arabic Printing Rules

- Use dedicated print components (`FamilyFormPrint.vue`, `DistributionRegisterPrint.vue`, `SummaryReportPrint.vue`).
- Use `@page { size: A4; margin: 12mm; }` and `@media print` rules hiding all chrome (`.no-print`).
- Ink-saving design: white background, crisp dark slate borders (`#334155`), light gray table headers (`#f1f5f9`), no heavy dark fills.
- Every printout header displays the dynamic Association Identity from `settings`:
  - Name, accreditation/license number, wilaya/commune, phone, address, logo (if set), active season name, and print date.
- Distribution register (`محضر التسليم A4`) MUST include a wide empty `التوقيع / البصمة` column for field verification, plus signature lines at bottom (`مسؤول لجنة التوزيع` / `رئيس الجمعية`).
