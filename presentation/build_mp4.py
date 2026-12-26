import os
import math
import shutil
import struct
import subprocess
import wave
from PIL import Image, ImageDraw, ImageFont, ImageFilter
import arabic_reshaper
from bidi.algorithm import get_display
import imageio_ffmpeg

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
ASSETS_DIR = os.path.join(BASE_DIR, "assets")
SCREENS_DIR = os.path.join(ASSETS_DIR, "screens")
AUDIO_DIR = os.path.join(BASE_DIR, "audio")
TMP_DIR = os.path.join(BASE_DIR, "_tmp_mp4")
OUT_MP4 = os.path.join(BASE_DIR, "qouffa_aid_system_1080p.mp4")

FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()
W, H = 1920, 1080
FPS = 24
SR = 22050

FONT_REG_PATH = r"C:\Windows\Fonts\segoeui.ttf"
FONT_BOLD_PATH = r"C:\Windows\Fonts\segoeuib.ttf"
if not os.path.isfile(FONT_BOLD_PATH):
    FONT_BOLD_PATH = r"C:\Windows\Fonts\tahomabd.ttf"
    FONT_REG_PATH = r"C:\Windows\Fonts\tahoma.ttf"

SLIDES = [
    {
        "id": "01_intro", "type": "hero",
        "title": "المقدمة",
        "badge": "إصدار سطح مكتب — 100% بدون إنترنت",
        "heroTitle": "نظام توزيع القفة التضامنية",
        "heroSub": "حل احترافي متكامل للجمعيات الخيرية لتنظيم حملات توزيع القفف في جميع المواسم والمناسبات طوال العام.",
        "pills": ["حساب فوري للنقاط", "ماسح ضوئي مدمج", "طباعة A4 موفّرة للحبر", "تشفير AES-256-GCM"],
        "caption": "أهلاً بكم في نظام توزيع القفة التضامنية. برنامج سطح مكتب احترافي مصمّم للجمعيات الخيرية لتنظيم حملات توزيع القفف في جميع المواسم والمناسبات طوال العام، ويعمل محلياً بالكامل بدون إنترنت، ليمنحكم تنظيماً دقيقاً وعدالةً في تحديد الأولويات وتقارير جاهزة للطباعة.",
        "lead_in": 1.6, "tail": 1.8,
    },
    {"id": "02_dashboard_top", "type": "screen", "src": "22.png", "title": "لوحة التحكم والإحصائيات", "caption": "نبدأ من لوحة التحكم والإحصائيات. تمنحكم نظرةً فوريةً على الموسم النشط من خلال أربع بطاقات رئيسية تعرض إجمالي الأسر المسجّلة، والقفف الموزّعة، والملفات قيد الانتظار أو المؤجّلة، وحالة كفاية القفف، مع إمكانية التبديل السريع بين المواسم من القائمة الجانبية.", "lead_in": 0.3, "tail": 1.5},
    {"id": "03_dashboard_charts", "type": "screen", "src": "02.png", "title": "الرسوم البيانية وتوزيع الحالات", "caption": "وفي أسفل اللوحة، تجدون رسوماً بيانية تفاعلية توضّح حالة التسليم، وتوزيع الأسر حسب الأحياء وحسب فئات الأولوية، إضافةً إلى قائمة الحالات الاجتماعية الأكثر تكراراً لمساعدتكم على اتخاذ القرار بسرعة وشفافية.", "lead_in": 0.3, "tail": 1.5},
    {"id": "04_families", "type": "screen", "src": "03.png", "title": "سجل الأسر المستفيدة", "caption": "في سجل الأسر المستفيدة، يمكنكم إدارة جميع الملفات بسهولة، مع بحث فوري وفلترة متعددة حسب الحي والحالة الاجتماعية وفئة الأولوية وحالة التسليم. كما يدعم السجل الاستيراد والتصدير عبر ملفات Excel، والتصدير المباشر المتوافق مع برنامج المحفظة المدرسية.", "lead_in": 0.3, "tail": 1.5},
    {"id": "05_add_family", "type": "screen", "src": "04.png", "title": "إضافة أسرة والماسح الضوئي (Scan)", "caption": "وعند إضافة أو تعديل أسرة، يُحسب مجموع نقاط الأولوية وفئة الاستحقاق تلقائياً ولحظياً فور اختيار الحالات الاجتماعية وعدد الأفراد والدخل الشهري. كما توفّر بطاقة الصورة الشخصية أربع طرق مرنة: الرفع المباشر، أو السحب والإفلات، أو اللصق السريع، أو تشغيل الماسح الضوئي مباشرةً من Windows مع قص الصورة وحفظها بصيغة WebP.", "lead_in": 0.3, "tail": 1.6},
    {"id": "06_baskets", "type": "screen", "src": "05.png", "title": "معيار القفة وتخطيط الكفاية", "caption": "تتيح لكم شاشة معيار القفة وتخطيط الكفاية تقسيم القفف إلى فئات واضحة حسب عدد أفراد الأسرة. ويقوم النظام تلقائياً بحساب عدد الأسر المطابقة، والاحتياج الكلي للموسم، والرصيد بالزيادة أو العجز، مع تنبيه فوري إذا وُجدت أسر غير مغطاة بأي فئة.", "lead_in": 0.3, "tail": 1.5},
    {"id": "06b_add_basket", "type": "screen", "src": "06.png", "title": "إضافة نوع قفة جديد", "caption": "ومن نافذة إضافة نوع قفة جديد، تحدّدون اسم الفئة، ونطاق عدد الأفراد من الحد الأدنى إلى الحد الأقصى، والكمية المتوفرة من هذا النوع لكامل الموسم بكل بساطة.", "lead_in": 0.3, "tail": 1.4},
    {"id": "06c_copy_baskets", "type": "screen", "src": "07.png", "title": "نسخ أنواع القفف من موسم آخر", "caption": "وإذا كانت لديكم مواسم سابقة، يمكّنكم خيار نسخ أنواع القفف من جلب الفئات التي لا تتداخل نطاقاتها تلقائياً من أي موسم مصدر بضغطة زر واحدة.", "lead_in": 0.3, "tail": 1.4},
    {"id": "07_basket_cycles", "type": "screen", "src": "08.png", "title": "زمن القفة وعدد الدورات", "caption": "كما يمكنكم تحديد زمن القفة سواءً كانت أسبوعية أو نصف شهرية أو شهرية، وضبط عدد الدورات في الموسم ليُحسب الاحتياج بدقة، مع إمكانية نسخ فئات القفف من أي موسم سابق بضغطة زر.", "lead_in": 0.3, "tail": 1.5},
    {"id": "08_social_cases", "type": "screen", "src": "09.png", "title": "الحالات الاجتماعية والأوزان", "caption": "في شاشة الحالات الاجتماعية والأوزان، تملكون مرونةً كاملة في إضافة أو تعديل الحالات مثل الأرملة وكفالة الأيتام وذوي الاحتياجات الخاصة، مع تحديد وزن النقاط ولون الشارة لكل حالة.", "lead_in": 0.3, "tail": 1.5},
    {"id": "08b_add_social_case", "type": "screen", "src": "10.png", "title": "إضافة حالة اجتماعية جديدة", "caption": "ومن نافذة إضافة حالة اجتماعية جديدة، تكتبون اسم الحالة، وتحدّدون وزن النقاط، وترتيب العرض، وتختارون لون الشارة المميّز من بين عشرة ألوان متناسقة.", "lead_in": 0.3, "tail": 1.4},
    {"id": "09_priority_tiers", "type": "screen", "src": "11.png", "title": "فئات الأولوية وحدود النقاط", "caption": "أما تبويب فئات الأولوية، فيمكّنكم من ضبط حدود النقاط الدنيا وأسماء الفئات وألوانها. وأي تعديل في النقاط أو الحدود ينعكس فوراً على ترتيب وتصنيف جميع الأسر داخل البرنامج.", "lead_in": 0.3, "tail": 1.5},
    {"id": "09b_add_priority_tier", "type": "screen", "src": "12.png", "title": "إضافة فئة أولوية جديدة", "caption": "وعند إضافة فئة أولوية جديدة، تحدّدون اسمها والحد الأدنى للنقاط مع منع تكرار نفس الحد بين فئتين، واختيار لونها لتمييزها بصرياً في الجداول والرسوم البيانية.", "lead_in": 0.3, "tail": 1.4},
    {"id": "10_seasons", "type": "screen", "src": "13.png", "title": "إدارة المواسم والترحيل", "caption": "عبر إدارة المواسم والترحيل، يمكنكم فتح مواسم جديدة للأعوام القادمة مع خيار ترحيل قوائم الأسر وحالاتها الاجتماعية تلقائياً، وتصفير حالة التسليم لتبدأوا الموسم الجديد دون إعادة إدخال البيانات.", "lead_in": 0.3, "tail": 1.5},
    {"id": "10b_new_season_modal", "type": "screen", "src": "14.png", "title": "فتح موسم جديد وترحيل الأسر", "caption": "وفي نافذة فتح موسم جديد، تدخلون اسم الموسم والسنة وزمن القفة وعدد الدورات، مع خيار الترحيل التلقائي لجميع الأسر وحالاتها الاجتماعية من الموسم الحالي.", "lead_in": 0.3, "tail": 1.5},
    {"id": "11_gaps", "type": "screen", "src": "21.png", "title": "فحص الفجوات والترقيم التسلسلي", "caption": "ولضمان سلامة الأرشيف الورقي، توفّر أداة فحص الفجوات كشفاً دقيقاً عن أي أرقام ملفات شاغرة أو متخلّفة في الترقيم التسلسلي، دون المساس بتطابق الملفات المرقّمة.", "lead_in": 0.3, "tail": 1.5},
    {"id": "12_printing", "type": "screen", "src": "15.png", "title": "الطباعة والتقارير الرسمية (A4)", "caption": "في قسم الطباعة والتقارير، صُمّمت القوالب بمقاس A4 موفّر للحبر، لتشمل محضر التوزيع الميداني للتوقيع، واستمارة المستفيد لكل أسرة، والتقرير الإحصائي الختامي، مع خيارات فلترة دقيقة وتصدير متوافق مع برنامج المحفظة.", "lead_in": 0.3, "tail": 1.5},
    {"id": "12b_printing_bottom", "type": "screen", "src": "16.png", "title": "اتجاه الصفحة والتصدير للمحفظة", "caption": "كما تتيح لكم الشاشة اختيار اتجاه الصفحة أفقياً أو عمودياً، وطباعة استمارات فارغة للملء اليدوي عند الحاجة، وتصدير قوائم الأسر مباشرةً بصيغة Excel المتوافقة مع برنامج المحفظة المدرسية.", "lead_in": 0.3, "tail": 1.5},
    {"id": "13_backup", "type": "screen", "src": "17.png", "title": "النسخ الاحتياطي المشفر والأمان", "caption": "لأن أمان بياناتكم أولوية، يتم النسخ الاحتياطي محلياً بتشفير قوي من معيار AES-256، مع التحقق من سلامة الملف عبر بصمة رقمية، وإنشاء نسخة وقائية تلقائية قبل أي عملية استرجاع.", "lead_in": 0.3, "tail": 1.5},
    {"id": "14_settings", "type": "screen", "src": "18.png", "title": "إعدادات هوية الجمعية", "caption": "وفي إعدادات هوية الجمعية، يمكنكم تخصيص اسم الجمعية وشعارها الرسمي، ومعلومات الاعتماد والولاية، وأسطر الترويسة التي تظهر تلقائياً في الشريط الجانبي وجميع المطبوعات الرسمية.", "lead_in": 0.3, "tail": 1.5},
    {"id": "14b_settings_bottom", "type": "screen", "src": "19.png", "title": "معاينة الترويسة والموسم النشط", "caption": "ويمكنكم كتابة أسطر الترويسة الرسمية سطراً لكل وصف، مع معاينة فورية ليمين الترويسة كما ستظهر عند الطباعة، واختيار الموسم النشط وحفظ الإعدادات.", "lead_in": 0.3, "tail": 1.5},
    {"id": "15_help", "type": "screen", "src": "20.png", "title": "مركز المساعدة ودليل الاستخدام", "caption": "كما يضم البرنامج مركز مساعدة ودليلاً شاملاً للاستخدام مع بحث فوري واختصارات لوحة المفاتيح، ليصل كل عضو في الفريق إلى المعلومة التي يحتاجها في ثوانٍ.", "lead_in": 0.3, "tail": 1.6},
    {
        "id": "16_outro", "type": "hero",
        "title": "الخاتمة",
        "badge": "شكراً لمتابعتكم",
        "heroTitle": "دقةٌ في التنظيم.. وعدالةٌ في التوزيع",
        "heroSub": "نظام توزيع القفة التضامنية — أمانٌ كامل لبياناتكم بدون إنترنت، لكل مواسم الخير والعطاء.",
        "pills": ["جاهز للعمل على Windows", "لكل مواسم التوزيع", "نسخ احتياطي مشفر"],
        "caption": "نظام توزيع القفة التضامنية: دقةٌ في التنظيم، وعدالةٌ في التوزيع، وأمانٌ كامل لبياناتكم بدون إنترنت، لكل مواسم الخير والعطاء. شكراً لمتابعتكم.",
        "lead_in": 0.4, "tail": 3.5,
    },
]

reshaper = arabic_reshaper.ArabicReshaper(configuration={
    "delete_harakat": False,
    "support_ligatures": True,
})


def ar(text: str) -> str:
    return get_display(reshaper.reshape(text))


def load_font(path, size):
    return ImageFont.truetype(path, size)


def wrap_arabic(draw, text, font, max_width):
    words = text.split()
    lines = []
    cur = ""
    for w in words:
        test = f"{cur} {w}".strip()
        bbox = draw.textbbox((0, 0), ar(test), font=font)
        if bbox[2] - bbox[0] <= max_width or not cur:
            cur = test
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


def make_gradient_bg():
    bg = Image.new("RGB", (W, H), (2, 20, 16))
    draw = ImageDraw.Draw(bg)
    for y in range(H):
        t = y / (H - 1)
        r = int(4 * (1 - t) + 2 * t)
        g = int(44 * (1 - t) + 20 * t)
        b = int(34 * (1 - t) + 16 * t)
        draw.line([(0, y), (W, y)], fill=(r, g, b))
    # Subtle top gold accent line
    draw.rectangle([0, 0, W, 5], fill=(245, 185, 36))
    return bg


def make_rounded_mask(size, radius):
    mask = Image.new("L", size, 0)
    d = ImageDraw.Draw(mask)
    d.rounded_rectangle([0, 0, size[0], size[1]], radius=radius, fill=255)
    return mask


def render_slide(slide, index, total, out_png, base_bg, logo_img, splash_img):
    canvas = base_bg.copy().convert("RGBA")
    draw = ImageDraw.Draw(canvas, "RGBA")

    f_badge = load_font(FONT_BOLD_PATH, 26)
    f_hero_title = load_font(FONT_BOLD_PATH, 68)
    f_hero_sub = load_font(FONT_REG_PATH, 32)
    f_pill = load_font(FONT_BOLD_PATH, 24)
    f_chip = load_font(FONT_BOLD_PATH, 25)
    f_caption = load_font(FONT_BOLD_PATH, 28)
    f_counter = load_font(FONT_BOLD_PATH, 23)

    if slide["type"] == "hero":
        # Full-bleed darkened splash background
        bg_cover = splash_img.resize((W, H), Image.Resampling.LANCZOS).filter(ImageFilter.GaussianBlur(2))
        canvas.paste(bg_cover.convert("RGBA"), (0, 0))
        overlay = Image.new("RGBA", (W, H), (2, 26, 20, 185))
        canvas = Image.alpha_composite(canvas, overlay)
        draw = ImageDraw.Draw(canvas, "RGBA")
        draw.rectangle([0, 0, W, 6], fill=(251, 191, 36, 220))

        # Centered logo with rounded gold border
        ls = 156
        logo_res = logo_img.resize((ls, ls), Image.Resampling.LANCZOS)
        lx, ly = (W - ls) // 2, 110
        draw.rounded_rectangle([lx - 6, ly - 6, lx + ls + 6, ly + ls + 6], radius=32, fill=(251, 191, 36, 170))
        mask = make_rounded_mask((ls, ls), 28)
        canvas.paste(logo_res, (lx, ly), mask)

        # Badge
        b_txt = ar(slide["badge"])
        bb = draw.textbbox((0, 0), b_txt, font=f_badge)
        bw, bh = bb[2] - bb[0] + 54, bb[3] - bb[1] + 22
        bx, by = (W - bw) // 2, 305
        draw.rounded_rectangle([bx, by, bx + bw, by + bh], radius=bh // 2, fill=(251, 191, 36, 40), outline=(251, 191, 36, 160), width=2)
        draw.text((W // 2, by + bh // 2), b_txt, font=f_badge, fill=(251, 191, 36, 255), anchor="mm")

        # Title
        draw.text((W // 2, 425), ar(slide["heroTitle"]), font=f_hero_title, fill=(255, 255, 255, 255), anchor="mm")

        # Subtitle wrapped
        sub_lines = wrap_arabic(draw, slide["heroSub"], f_hero_sub, 1280)
        sy = 515
        for line in sub_lines:
            draw.text((W // 2, sy), ar(line), font=f_hero_sub, fill=(226, 245, 236, 235), anchor="mm")
            sy += 50

        # Pills row
        pills = slide["pills"]
        pill_dims = []
        for p in pills:
            pt = ar(p)
            pb = draw.textbbox((0, 0), pt, font=f_pill)
            pill_dims.append((pt, pb[2] - pb[0] + 44, pb[3] - pb[1] + 22))
        gap = 18
        total_pw = sum(d[1] for d in pill_dims) + gap * (len(pill_dims) - 1)
        px = (W - total_pw) // 2
        py = sy + 20
        for pt, pw, ph in pill_dims:
            draw.rounded_rectangle([px, py, px + pw, py + ph], radius=ph // 2, fill=(255, 255, 255, 26), outline=(255, 255, 255, 70), width=2)
            draw.text((px + pw // 2, py + ph // 2), pt, font=f_pill, fill=(236, 253, 245, 255), anchor="mm")
            px += pw + gap

        # Spoken caption box on Hero slides too
        f_hero_cap = load_font(FONT_BOLD_PATH, 26)
        cap_lines = wrap_arabic(draw, slide["caption"], f_hero_cap, W - 220)
        line_h = 38
        cap_h = max(62, len(cap_lines) * line_h + 24)
        cap_y = H - cap_h - 32
        cap_max_w = max(draw.textbbox((0, 0), ar(ln), font=f_hero_cap)[2] - draw.textbbox((0, 0), ar(ln), font=f_hero_cap)[0] for ln in cap_lines)
        box_w = min(W - 120, cap_max_w + 80)
        box_x = (W - box_w) // 2
        draw.rounded_rectangle([box_x, cap_y, box_x + box_w, cap_y + cap_h], radius=18, fill=(2, 24, 19, 232), outline=(251, 191, 36, 120), width=2)
        cy = cap_y + 12 + line_h // 2
        for ln in cap_lines:
            draw.text((W // 2, cy), ar(ln), font=f_hero_cap, fill=(248, 250, 252, 255), anchor="mm")
            cy += line_h
    else:
        # Top Header Bar
        # Right: brand chip
        brand_txt = ar("نظام توزيع القفة التضامنية")
        bb = draw.textbbox((0, 0), brand_txt, font=f_chip)
        bw = bb[2] - bb[0] + 82
        bx = W - 44 - bw
        draw.rounded_rectangle([bx, 22, bx + bw, 72], radius=25, fill=(2, 44, 34, 230), outline=(251, 191, 36, 120), width=2)
        mini_logo = logo_img.resize((32, 32), Image.Resampling.LANCZOS)
        canvas.paste(mini_logo, (bx + bw - 44, 31), make_rounded_mask((32, 32), 8))
        draw.text((bx + (bw - 46) // 2, 47), brand_txt, font=f_chip, fill=(248, 250, 252, 255), anchor="mm")

        # Center: slide title chip
        t_txt = ar(slide["title"])
        tb = draw.textbbox((0, 0), t_txt, font=f_chip)
        tw = tb[2] - tb[0] + 58
        tx = (W - tw) // 2
        draw.rounded_rectangle([tx, 22, tx + tw, 72], radius=25, fill=(2, 44, 34, 235), outline=(255, 255, 255, 65), width=2)
        draw.text((W // 2, 47), t_txt, font=f_chip, fill=(251, 191, 36, 255), anchor="mm")

        # Left: slide counter
        cnt_txt = f"{index + 1} / {total}"
        cb = draw.textbbox((0, 0), cnt_txt, font=f_counter)
        cw = cb[2] - cb[0] + 44
        draw.rounded_rectangle([44, 24, 44 + cw, 70], radius=23, fill=(0, 0, 0, 140), outline=(255, 255, 255, 60), width=2)
        draw.text((44 + cw // 2, 47), cnt_txt, font=f_counter, fill=(236, 253, 245, 240), anchor="mm")

        # Screenshot Frame (clean centered fit leaving room for full spoken caption)
        f_caption = load_font(FONT_BOLD_PATH, 24)
        cap_lines = wrap_arabic(draw, slide["caption"], f_caption, W - 200)
        line_h = 34
        cap_h = max(56, len(cap_lines) * line_h + 22)
        cap_y = H - cap_h - 18

        avail_h = cap_y - 98
        max_fw, max_fh = W - 110, avail_h
        scr = Image.open(os.path.join(SCREENS_DIR, slide["src"])).convert("RGB")
        sw, sh = scr.size
        scale = min(max_fw / sw, max_fh / sh)
        nw, nh = int(sw * scale), int(sh * scale)
        scr_res = scr.resize((nw, nh), Image.Resampling.LANCZOS)
        fx = (W - nw) // 2
        fy = 84 + (avail_h - nh) // 2
        # Frame border + shadow
        draw.rounded_rectangle([fx - 5, fy - 5, fx + nw + 5, fy + nh + 5], radius=16, fill=(251, 191, 36, 95))
        canvas.paste(scr_res, (fx, fy), make_rounded_mask((nw, nh), 12))

        # Bottom Caption Bar (full exact spoken text)
        cap_max_w = max(draw.textbbox((0, 0), ar(ln), font=f_caption)[2] - draw.textbbox((0, 0), ar(ln), font=f_caption)[0] for ln in cap_lines)
        box_w = min(W - 100, cap_max_w + 76)
        box_x = (W - box_w) // 2
        draw.rounded_rectangle([box_x, cap_y, box_x + box_w, cap_y + cap_h], radius=16, fill=(2, 24, 19, 236), outline=(251, 191, 36, 115), width=2)
        cy = cap_y + 11 + line_h // 2
        for ln in cap_lines:
            draw.text((W // 2, cy), ar(ln), font=f_caption, fill=(248, 250, 252, 255), anchor="mm")
            cy += line_h

        # Bottom progress bar
        prog_w = int(W * ((index + 1) / total))
        draw.rectangle([0, H - 7, W, H], fill=(255, 255, 255, 35))
        draw.rectangle([W - prog_w, H - 7, W, H], fill=(245, 185, 36, 235))

    canvas.convert("RGB").save(out_png, "PNG", optimize=True)


def decode_audio_to_pcm(input_path, out_wav):
    cmd = [
        FFMPEG, "-y", "-hide_banner", "-loglevel", "error",
        "-i", input_path,
        "-ac", "2", "-ar", str(SR), "-f", "wav", "-acodec", "pcm_s16le",
        out_wav
    ]
    subprocess.run(cmd, check=True)
    with wave.open(out_wav, "rb") as wf:
        raw = wf.readframes(wf.getnframes())
    count = len(raw) // 2
    samples = struct.unpack(f"<{count}h", raw)
    # Return interleaved stereo floats [-1, 1]
    return samples


def build_master_audio_and_timings():
    print("Building master audio track with smooth auto-ducking...")
    voice_clips = []
    timings = []
    cursor_s = 0.0

    for slide in SLIDES:
        mp3_path = os.path.join(AUDIO_DIR, f"{slide['id']}.mp3")
        wav_path = os.path.join(TMP_DIR, f"{slide['id']}.wav")
        samples = decode_audio_to_pcm(mp3_path, wav_path)
        n_frames = len(samples) // 2
        dur_s = n_frames / SR
        lead = slide["lead_in"]
        tail = slide["tail"]
        slot_dur = lead + dur_s + tail

        start_frame = int(round((cursor_s + lead) * SR))
        voice_clips.append((start_frame, samples, n_frames))
        timings.append(slot_dur)
        cursor_s += slot_dur

    total_frames = int(math.ceil(cursor_s * SR))
    print(f"  Total video duration: {cursor_s:.1f}s ({cursor_s/60:.2f} min)")

    # Load looping bg_music.wav
    bg_path = os.path.join(AUDIO_DIR, "bg_music.wav")
    with wave.open(bg_path, "rb") as wf:
        bg_raw = wf.readframes(wf.getnframes())
    bg_samples = struct.unpack(f"<{len(bg_raw)//2}h", bg_raw)
    bg_n_frames = len(bg_samples) // 2

    # Build speaking mask (1 where voice is active, 0 during silence/pauses)
    speaking = bytearray(total_frames)
    for start_f, _samples, n_f in voice_clips:
        end_f = min(total_frames, start_f + n_f)
        for i in range(max(0, start_f), end_f):
            speaking[i] = 1

    # Place voice into buffer
    voice_buf_l = [0.0] * total_frames
    voice_buf_r = [0.0] * total_frames
    for start_f, samples, n_f in voice_clips:
        for i in range(n_f):
            idx = start_f + i
            if 0 <= idx < total_frames:
                voice_buf_l[idx] += samples[i * 2] / 32768.0
                voice_buf_r[idx] += samples[i * 2 + 1] / 32768.0

    # Smooth auto-ducking envelope (attack ~0.35s, release ~1.15s)
    duck_low = 0.11    # soft music while narrator speaks
    duck_high = 0.46   # swells smoothly during pauses / intro / outro
    attack_alpha = 1.0 - math.exp(-1.0 / (0.30 * SR))
    release_alpha = 1.0 - math.exp(-1.0 / (1.10 * SR))

    fade_in_f = int(1.2 * SR)
    fade_out_f = int(2.6 * SR)

    out_bytes = bytearray(total_frames * 4)
    env = duck_high
    for i in range(total_frames):
        target = duck_low if speaking[i] else duck_high
        alpha = attack_alpha if target < env else release_alpha
        env += (target - env) * alpha

        # Master music fade in / fade out
        master_m = 1.0
        if i < fade_in_f:
            master_m = i / fade_in_f
        elif i > total_frames - fade_out_f:
            master_m = max(0.0, (total_frames - i) / fade_out_f)

        bi = (i % bg_n_frames) * 2
        ml = (bg_samples[bi] / 32768.0) * env * master_m
        mr = (bg_samples[bi + 1] / 32768.0) * env * master_m

        l = voice_buf_l[i] * 0.96 + ml
        r = voice_buf_r[i] * 0.96 + mr

        # Soft safety limiter
        l = max(-0.98, min(0.98, l))
        r = max(-0.98, min(0.98, r))
        struct.pack_into("<hh", out_bytes, i * 4, int(l * 32767), int(r * 32767))

    master_wav = os.path.join(TMP_DIR, "master_audio.wav")
    with wave.open(master_wav, "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(out_bytes)

    return master_wav, timings


def main():
    if os.path.isdir(TMP_DIR):
        shutil.rmtree(TMP_DIR)
    os.makedirs(TMP_DIR, exist_ok=True)

    print("1/4 Rendering 23 crisp 1920x1080 slide frames...")
    base_bg = make_gradient_bg()
    logo_img = Image.open(os.path.join(ASSETS_DIR, "app-icon.png")).convert("RGBA")
    splash_img = Image.open(os.path.join(ASSETS_DIR, "splash-bg.jpg")).convert("RGB")

    slide_pngs = []
    for i, slide in enumerate(SLIDES):
        out_png = os.path.join(TMP_DIR, f"slide_{i:02d}.png")
        render_slide(slide, i, len(SLIDES), out_png, base_bg, logo_img, splash_img)
        slide_pngs.append(out_png)
    print(f"  OK  Rendered {len(slide_pngs)} PNG frames.")

    print("2/4 Mixing voiceovers + smooth auto-ducked background music...")
    master_wav, timings = build_master_audio_and_timings()
    print("  OK  master_audio.wav ready.")

    print("3/4 Encoding video segments with smooth fade transitions...")
    concat_lines = []
    for i, (png, dur) in enumerate(zip(slide_pngs, timings)):
        seg_mp4 = os.path.join(TMP_DIR, f"seg_{i:02d}.mp4")
        fade_in = 0.45
        fade_out = 0.40
        fade_out_st = max(0.0, dur - fade_out)
        vf = (
            f"format=yuv420p,"
            f"fade=t=in:st=0:d={fade_in:.2f},"
            f"fade=t=out:st={fade_out_st:.2f}:d={fade_out:.2f}"
        )
        cmd = [
            FFMPEG, "-y", "-hide_banner", "-loglevel", "error",
            "-loop", "1", "-framerate", str(FPS),
            "-i", png,
            "-t", f"{dur:.3f}",
            "-vf", vf,
            "-c:v", "libx264", "-preset", "ultrafast", "-tune", "stillimage", "-crf", "21",
            "-r", str(FPS), "-pix_fmt", "yuv420p",
            seg_mp4,
        ]
        subprocess.run(cmd, check=True)
        seg_esc = seg_mp4.replace("\\", "/")
        concat_lines.append(f"file '{seg_esc}'")
        print(f"  OK  Segment {i+1:02d}/{len(SLIDES)} ({dur:.1f}s)")

    concat_txt = os.path.join(TMP_DIR, "concat.txt")
    with open(concat_txt, "w", encoding="utf-8") as f:
        f.write("\n".join(concat_lines) + "\n")

    print("4/4 Concatenating video and muxing master audio into final MP4...")
    cmd = [
        FFMPEG, "-y", "-hide_banner", "-loglevel", "error",
        "-f", "concat", "-safe", "0", "-i", concat_txt,
        "-i", master_wav,
        "-c:v", "copy",
        "-c:a", "aac", "-b:a", "192k",
        "-shortest",
        "-movflags", "+faststart",
        OUT_MP4,
    ]
    subprocess.run(cmd, check=True)

    shutil.rmtree(TMP_DIR, ignore_errors=True)
    size_mb = os.path.getsize(OUT_MP4) / (1024 * 1024)
    print(f"\nDONE! Saved MP4: {OUT_MP4} ({size_mb:.2f} MB)")


if __name__ == "__main__":
    main()
