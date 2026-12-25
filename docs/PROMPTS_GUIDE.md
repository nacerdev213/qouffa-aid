# Phase Prompt Template (Token-Saving)

When starting any phase with your AI coding agent, copy this short structure:

```text
اقرأ AGENTS.md ونفّذ [المرحلة X] فقط من docs/ROADMAP.md.
الملفات المرجعية المطلوبة لهذه المرحلة فقط:
- [اذكر 2–3 ملفات skill/doc فقط]

المطلوب:
1. ...
2. ...

ممنوع تعديل ملفات خارج نطاق المرحلة أو إضافة ميزات مخزون/تبرعات.
تحقق بالأمر npm run build (و cargo check عند تعديل Rust) ثم أعطني ملخصاً مختصراً جداً.
```
