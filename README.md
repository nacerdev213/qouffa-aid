# منظومة تسيير توزيع قفة رمضان (`qouffa-aid`)

تطبيق مكتبي محلي بالكامل (**100% Offline**) للجمعيات الخيرية، مبني باستخدام **Tauri v2 + Rust + SQLite + Vue 3 + Pinia + Tailwind CSS (RTL)** لتنظيم ملفات الأسر المستفيدة، حساب نقاط الأولوية، إدارة المواسم، استيراد وتصدير Excel، الطباعة الرسمية A4، والنسخ الاحتياطي المشفر (`.qaid`).

## المتطلبات الأساسية
- Node.js (v18+) و `npm`
- Rust (`rustc` و `cargo`)
- أدوات بناء Windows (Visual Studio C++ Build Tools و WebView2)

## التشغيل والبناء
```bash
# تثبيت الاعتماديات
npm install

# التشغيل في وضع التطوير
npm run tauri dev

# بناء الواجهة الأمامية فقط
npm run build

# بناء ملف التثبيت النهائي لنظام Windows (NSIS / MSI)
npm run tauri build
```

ملفات التثبيت النهائية تُنتَج داخل:
- `src-tauri/target/release/bundle/nsis/`
- `src-tauri/target/release/bundle/msi/`

## هيكل الوثائق المرجعية
- `AGENTS.md` — القواعد العليا للمشروع.
- `docs/ROADMAP.md` — خارطة الطريق ذات الـ 7 مراحل (مكتملة).
- `docs/ARCHITECTURE.md` — هيكل المجلدات ومخازن Pinia وعقد أوامر Tauri v2.
- `docs/DATABASE_SCHEMA.sql` — مخطط قاعدة البيانات SQLite.
- `docs/DESIGN_SYSTEM.md` — نظام التصميم UI/UX (الزمردي والذهبي، Cairo RTL).
- `docs/SCORING_SYSTEM.md` — معادلة التنقيط وتصنيف فئات الاستحقاق.

## تنبيه الاستخدام والتطوير
هذا البرنامج مجاني ومفتوح الاستخدام للجمعيات واللجان الخيرية. للتطوير أو التخصيص أو بناء أنظمة مشابهة، يُرجى التواصل مباشرة عبر البيانات أعلاه. (المطور لا يجمع أي تبرعات ولا يمثّل أي جمعية).
