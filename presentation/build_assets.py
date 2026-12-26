import asyncio
import math
import os
import struct
import wave
import edge_tts

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
AUDIO_DIR = os.path.join(BASE_DIR, "audio")
os.makedirs(AUDIO_DIR, exist_ok=True)

VOICE = "ar-SA-HamedNeural"
RATE = "-4%"

SLIDES = [
    (
        "01_intro",
        "أهلاً بكم في نِظامِ تَوزيعِ القُفَّةِ التَّضامُنيَّة. برنامج سطح مكتب احترافي مصمّم للجمعيات الخيرية لتنظيم حملات توزيع القفف في جميع المواسم والمناسبات طوال العام، ويعمل محلياً بالكامل بدون إنترنت، ليمنحكم تنظيماً دقيقاً وعدالةً في تحديد الأولويات وتقارير جاهزة للطباعة."
    ),
    (
        "02_dashboard_top",
        "نبدأ من لوحة التحكم والإحصائيات. تمنحكم نظرةً فوريةً على الموسم النشط من خلال أربع بطاقات رئيسية تعرض إجمالي الأسر المسجّلة، والقفف الموزّعة، والملفات قيد الانتظار أو المؤجّلة، وحالة كفاية القفف، مع إمكانية التبديل السريع بين المواسم من القائمة الجانبية."
    ),
    (
        "03_dashboard_charts",
        "وفي أسفل اللوحة، تجدون رسوماً بيانية تفاعلية توضّح حالة التسليم، وتوزيع الأسر حسب الأحياء وحسب فئات الأولوية، إضافةً إلى قائمة الحالات الاجتماعية الأكثر تكراراً لمساعدتكم على اتخاذ القرار بسرعة وشفافية."
    ),
    (
        "04_families",
        "في سجل الأسر المستفيدة، يمكنكم إدارة جميع الملفات بسهولة، مع بحث فوري وفلترة متعددة حسب الحي والحالة الاجتماعية وفئة الأولوية وحالة التسليم. كما يدعم السجل الاستيراد والتصدير عبر ملفات إكسل، والتصدير المباشر المتوافق مع برنامج المحفظة المدرسية."
    ),
    (
        "05_add_family",
        "وعند إضافة أو تعديل أسرة، يُحسب مجموع نقاط الأولوية وفئة الاستحقاق تلقائياً ولحظياً فور اختيار الحالات الاجتماعية وعدد الأفراد والدخل الشهري. كما توفّر بطاقة الصورة الشخصية أربع طرق مرنة: الرفع المباشر، أو السحب والإفلات، أو اللصق السريع، أو تشغيل الماسح الضوئي مباشرةً من ويندوز مع قص الصورة وحفظها بصيغة ويب بي."
    ),
    (
        "06_baskets",
        "تتيح لكم شاشة معيار القفة وتخطيط الكفاية تقسيم القفف إلى فئات واضحة حسب عدد أفراد الأسرة. ويقوم النظام تلقائياً بحساب عدد الأسر المطابقة، والاحتياج الكلي للموسم، والرصيد بالزيادة أو العجز، مع تنبيه فوري إذا وُجدت أسر غير مغطاة بأي فئة."
    ),
    (
        "06b_add_basket",
        "ومن نافذة إضافة نوع قفة جديد، تحدّدون اسم الفئة، ونطاق عدد الأفراد من الحد الأدنى إلى الحد الأقصى، والكمية المتوفرة من هذا النوع لكامل الموسم بكل بساطة."
    ),
    (
        "06c_copy_baskets",
        "وإذا كانت لديكم مواسم سابقة، يمكّنكم خيار نسخ أنواع القفف من جلب الفئات التي لا تتداخل نطاقاتها تلقائياً من أي موسم مصدر بضغطة زر واحدة."
    ),
    (
        "07_basket_cycles",
        "كما يمكنكم تحديد زمن القفة سواءً كانت أسبوعية أو نصف شهرية أو شهرية، وضبط عدد الدورات في الموسم ليُحسب الاحتياج بدقة، مع إمكانية نسخ فئات القفف من أي موسم سابق بضغطة زر."
    ),
    (
        "08_social_cases",
        "في شاشة الحالات الاجتماعية والأوزان، تملكون مرونةً كاملة في إضافة أو تعديل الحالات مثل الأرملة وكفالة الأيتام وذوي الاحتياجات الخاصة، مع تحديد وزن النقاط ولون الشارة لكل حالة."
    ),
    (
        "08b_add_social_case",
        "ومن نافذة إضافة حالة اجتماعية جديدة، تكتبون اسم الحالة، وتحدّدون وزن النقاط، وترتيب العرض، وتختارون لون الشارة المميّز من بين عشرة ألوان متناسقة."
    ),
    (
        "09_priority_tiers",
        "أما تبويب فئات الأولوية، فيمكّنكم من ضبط حدود النقاط الدنيا وأسماء الفئات وألوانها. وأي تعديل في النقاط أو الحدود ينعكس فوراً على ترتيب وتصنيف جميع الأسر داخل البرنامج."
    ),
    (
        "09b_add_priority_tier",
        "وعند إضافة فئة أولوية جديدة، تحدّدون اسمها والحد الأدنى للنقاط مع منع تكرار نفس الحد بين فئتين، واختيار لونها لتمييزها بصرياً في الجداول والرسوم البيانية."
    ),
    (
        "10_seasons",
        "عبر إدارة المواسم والترحيل، يمكنكم فتح مواسم جديدة للأعوام القادمة مع خيار ترحيل قوائم الأسر وحالاتها الاجتماعية تلقائياً، وتصفير حالة التسليم لتبدأوا الموسم الجديد دون إعادة إدخال البيانات."
    ),
    (
        "10b_new_season_modal",
        "وفي نافذة فتح موسم جديد، تدخلون اسم الموسم والسنة وزمن القفة وعدد الدورات، مع خيار الترحيل التلقائي لجميع الأسر وحالاتها الاجتماعية من الموسم الحالي."
    ),
    (
        "11_gaps",
        "ولضمان سلامة الأرشيف الورقي، توفّر أداة فحص الفجوات كشفاً دقيقاً عن أي أرقام ملفات شاغرة أو متخلّفة في الترقيم التسلسلي، دون المساس بتطابق الملفات المرقّمة."
    ),
    (
        "12_printing",
        "في قسم الطباعة والتقارير، صُمّمت القوالب بمقاس إيه فور موفّر للحبر، لتشمل محضر التوزيع الميداني للتوقيع، واستمارة المستفيد لكل أسرة، والتقرير الإحصائي الختامي، مع خيارات فلترة دقيقة وتصدير متوافق مع برنامج المحفظة."
    ),
    (
        "12b_printing_bottom",
        "كما تتيح لكم الشاشة اختيار اتجاه الصفحة أفقياً أو عمودياً، وطباعة استمارات فارغة للملء اليدوي عند الحاجة، وتصدير قوائم الأسر مباشرةً بصيغة إكسل المتوافقة مع برنامج المحفظة المدرسية."
    ),
    (
        "13_backup",
        "لأن أمان بياناتكم أولوية، يتم النسخ الاحتياطي محلياً بتشفير قوي من معيار إيه إي إس مئتين وستة وخمسين، مع التحقق من سلامة الملف عبر بصمة رقمية، وإنشاء نسخة وقائية تلقائية قبل أي عملية استرجاع."
    ),
    (
        "14_settings",
        "وفي إعدادات هوية الجمعية، يمكنكم تخصيص اسم الجمعية وشعارها الرسمي، ومعلومات الاعتماد والولاية، وأسطر الترويسة التي تظهر تلقائياً في الشريط الجانبي وجميع المطبوعات الرسمية."
    ),
    (
        "14b_settings_bottom",
        "ويمكنكم كتابة أسطر الترويسة الرسمية سطراً لكل وصف، مع معاينة فورية ليمين الترويسة كما ستظهر عند الطباعة، واختيار الموسم النشط وحفظ الإعدادات."
    ),
    (
        "15_help",
        "كما يضم البرنامج مركز مساعدة ودليلاً شاملاً للاستخدام مع بحث فوري واختصارات لوحة المفاتيح، ليصل كل عضو في الفريق إلى المعلومة التي يحتاجها في ثوانٍ."
    ),
    (
        "16_outro",
        "نِظامُ تَوزيعِ القُفَّةِ التَّضامُنيَّة: دقةٌ في التنظيم، وعدالةٌ في التوزيع، وأمانٌ كامل لبياناتكم بدون إنترنت، لكل مواسم الخير والعطاء. شكراً لمتابعتكم."
    ),
]


async def generate_voiceovers():
    print(f"Checking {len(SLIDES)} voiceover clips using {VOICE}...")
    for key, text in SLIDES:
        out_path = os.path.join(AUDIO_DIR, f"{key}.mp3")
        if os.path.isfile(out_path) and os.path.getsize(out_path) > 1000:
            print(f"  SKIP {key}.mp3 (already exists)")
            continue
        comm = edge_tts.Communicate(text=text, voice=VOICE, rate=RATE)
        await comm.save(out_path)
        size_kb = os.path.getsize(out_path) / 1024
        print(f"  OK   {key}.mp3  ({size_kb:.1f} KB)")


def generate_ambient_music(out_path, duration=64.0, sr=44100):
    """
    Generates a warm, serene, loopable ambient pad in pure Python.
    Uses a slow 4-chord progression (Dm9 -> Bbmaj7 -> Fmaj7 -> C6)
    with soft sine/triangle overtones, gentle slow LFO shimmer,
    and seamless crossfade at the loop boundary.
    """
    print(f"Generating ambient background music ({duration:.0f}s)...")
    # Chord voicings in Hz (warm low-mid registers, never harsh)
    chords = [
        [146.83, 220.00, 261.63, 329.63, 392.00],  # Dm9
        [116.54, 174.61, 220.00, 293.66, 349.23],  # Bbmaj7
        [174.61, 220.00, 261.63, 329.63, 440.00],  # Fmaj7
        [130.81, 196.00, 220.00, 261.63, 329.63],  # C6
    ]
    chord_len = duration / len(chords)
    fade_time = 3.0  # crossfade overlap between chords
    total_samples = int(duration * sr)

    # Precompute gentle bell/pluck shimmer notes per chord
    shimmer_notes = [
        [587.33, 659.25, 523.25],  # D5, E5, C5
        [440.00, 587.33, 523.25],  # A4, D5, C5
        [523.25, 659.25, 587.33],  # C5, E5, D5
        [523.25, 440.00, 392.00],  # C5, A4, G4
    ]

    two_pi = 2.0 * math.pi
    raw = bytearray()

    for n in range(total_samples):
        t = n / sr
        left = 0.0
        right = 0.0

        for ci, notes in enumerate(chords):
            start = ci * chord_len
            # Wrap-around distance for seamless loop
            dt = t - start
            if dt < -duration / 2:
                dt += duration
            elif dt > duration / 2:
                dt -= duration

            if -fade_time <= dt <= chord_len + fade_time:
                if dt < 0:
                    env = 0.5 * (1.0 + math.cos(math.pi * (dt / fade_time)))
                elif dt > chord_len:
                    env = 0.5 * (1.0 + math.cos(math.pi * ((dt - chord_len) / fade_time)))
                else:
                    env = 1.0

                pad_l = 0.0
                pad_r = 0.0
                for j, f in enumerate(notes):
                    # Subtle detune for rich stereo width
                    detune = 0.0022 * (j % 3 - 1)
                    phase_l = two_pi * f * (1.0 + detune) * t
                    phase_r = two_pi * f * (1.0 - detune) * t
                    # Fundamental + very soft 2nd harmonic
                    tone_l = math.sin(phase_l) + 0.14 * math.sin(2.0 * phase_l)
                    tone_r = math.sin(phase_r) + 0.14 * math.sin(2.0 * phase_r)
                    # Bass note slightly stronger, upper voices softer
                    weight = 0.36 if j == 0 else (0.20 if j == 1 else 0.13)
                    # Gentle breathing LFO
                    lfo = 0.88 + 0.12 * math.sin(two_pi * (0.09 + 0.03 * j) * t + j)
                    pad_l += tone_l * weight * lfo
                    pad_r += tone_r * weight * lfo

                left += pad_l * env
                right += pad_r * env

                # Soft melodic shimmer bell notes inside the chord
                if 0.0 <= dt < chord_len:
                    s_notes = shimmer_notes[ci]
                    step = chord_len / (len(s_notes) + 0.8)
                    for k, sf in enumerate(s_notes):
                        nt = dt - (1.2 + k * step)
                        if 0.0 <= nt < 6.0:
                            bell_env = math.exp(-nt * 0.72) * min(1.0, nt / 0.08)
                            bell = (
                                math.sin(two_pi * sf * nt)
                                + 0.22 * math.sin(two_pi * sf * 2.0 * nt) * math.exp(-nt * 1.4)
                            )
                            pan = 0.35 + 0.30 * (k % 2)
                            left += bell * bell_env * 0.09 * (1.0 - pan)
                            right += bell * bell_env * 0.09 * pan

        # Gentle master scaling (safe headroom, no clipping)
        sl = max(-1.0, min(1.0, left * 0.38))
        sr_val = max(-1.0, min(1.0, right * 0.38))
        raw += struct.pack("<hh", int(sl * 32767), int(sr_val * 32767))

    with wave.open(out_path, "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(raw)

    size_mb = os.path.getsize(out_path) / (1024 * 1024)
    print(f"  OK  {os.path.basename(out_path)}  ({size_mb:.2f} MB)")


async def main():
    await generate_voiceovers()
    bg_path = os.path.join(AUDIO_DIR, "bg_music.wav")
    if os.path.isfile(bg_path) and os.path.getsize(bg_path) > 100000:
        print("  SKIP bg_music.wav (already exists)")
    else:
        generate_ambient_music(bg_path, duration=64.0, sr=22050)
    print("All audio assets ready.")


if __name__ == "__main__":
    asyncio.run(main())
