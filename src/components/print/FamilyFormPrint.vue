<script setup>
import { computed } from 'vue'
import {
  calculatePriorityScore,
  getPriorityTier,
} from '../../utils/scoring'

const props = defineProps({
  families: {
    type: Array,
    default: () => [],
  },
  family: {
    type: Object,
    default: null,
  },
  blank: {
    type: Boolean,
    default: false,
  },
  copies: {
    type: Number,
    default: 1,
  },
  settings: {
    type: Object,
    required: true,
  },
  seasonName: {
    type: String,
    default: '',
  },
  socialCases: {
    type: Array,
    default: () => [],
  },
  priorityTiers: {
    type: Array,
    default: () => [],
  },
  basketTypes: {
    type: Array,
    default: () => [],
  },
  avatarCache: {
    type: Object,
    default: () => ({}),
  },
  avatarDataUri: {
    type: String,
    default: '',
  },
  logoDataUri: {
    type: String,
    default: '',
  },
})

const headerLines = computed(() =>
  String(props.settings?.header_lines || '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
)

const DEPENDENT_ROWS = Array.from({ length: 10 }, (_, i) => String(i + 1).padStart(2, '0'))

const MARITAL_OPTIONS = [
  { key: 'single_m', label: 'أعزب' },
  { key: 'single_f', label: 'عزباء' },
  { key: 'married', label: 'متزوج(ة)' },
  { key: 'divorced', label: 'مطلق(ة)' },
  { key: 'widowed', label: 'أرمل(ة)' },
  { key: 'neglect', label: 'إهمال عائلي' },
  { key: 'other', label: 'حالات أخرى' },
]

const renderItems = computed(() => {
  if (props.blank) {
    const count = Math.max(1, Math.min(100, Math.floor(Number(props.copies) || 1)))
    return Array.from({ length: count }, (_, i) => ({
      __blankKey: `blank-${i}`,
      __isBlank: true,
    }))
  }
  const list =
    Array.isArray(props.families) && props.families.length > 0
      ? props.families
      : props.family
        ? [props.family]
        : []
  return list.map((fam) => ({ ...fam, __isBlank: false }))
})

const casesById = computed(() => {
  const map = new Map()
  for (const c of props.socialCases || []) {
    if (c && c.id != null) map.set(c.id, c)
  }
  return map
})

function isBlankItem(fam) {
  return props.blank || Boolean(fam?.__isBlank)
}

function getScore(fam) {
  if (isBlankItem(fam)) return null
  return calculatePriorityScore(fam, props.socialCases)
}

function getTier(fam) {
  if (isBlankItem(fam)) return null
  return getPriorityTier(getScore(fam), props.priorityTiers)
}

function getCaseIds(fam) {
  if (isBlankItem(fam) || !Array.isArray(fam?.case_ids)) return []
  return fam.case_ids
}

function hasSocialCase(fam, caseItem) {
  if (isBlankItem(fam) || !caseItem) return false
  return (fam.case_ids || []).includes(caseItem.id)
}

function isMaritalChecked(fam, optionKey) {
  if (isBlankItem(fam)) return false
  const ids = getCaseIds(fam)
  if (ids.length === 0) return false
  for (const id of ids) {
    const c = casesById.value.get(id)
    const name = String(c?.name || '').trim()
    if (!name) continue
    if (optionKey === 'widowed' && (name.includes('أرمل') || name.includes('ارمل'))) {
      return true
    }
    if (optionKey === 'divorced' && name.includes('مطلق')) {
      return true
    }
  }
  return false
}

function getAvatarFor(fam) {
  if (isBlankItem(fam)) return ''
  if (fam?.avatar_filename && props.avatarCache?.[fam.avatar_filename]) {
    return props.avatarCache[fam.avatar_filename]
  }
  if (renderItems.value.length === 1 && props.avatarDataUri) {
    return props.avatarDataUri
  }
  return ''
}

function getBasketTypeName(fam) {
  if (isBlankItem(fam)) return ''
  const count = Number(fam?.members_count) || 0
  const list = Array.isArray(props.basketTypes) ? props.basketTypes : []
  const matched = list.find(
    (bt) => count >= Number(bt.min_members) && count <= Number(bt.max_members)
  )
  return matched ? matched.name : ''
}

function formatIncome(value) {
  const num = Number(value)
  if (!Number.isFinite(num) || num < 0) return '0 دج'
  return `${num.toLocaleString('ar-DZ')} دج`
}
</script>

<template>
  <div dir="rtl" class="bg-white text-black font-sans">
    <article
      v-for="(fam, idx) in renderItems"
      :key="fam.__blankKey || fam.id || idx"
      :class="[
        'official-form-page',
        idx < renderItems.length - 1 ? 'print-page-break' : '',
      ]"
    >
      <!-- Top Header: Independent Republic Block + Symmetric 3-Column Row -->
      <header class="form-header">
        <!-- Full-Width Centered Republic & Wilaya Block -->
        <div class="form-header-republic">
          <p class="text-[11.5px] font-extrabold tracking-tight leading-snug">
            الجمهورية الجزائرية الديمقراطية الشعبية
          </p>
          <p class="text-[11px] font-bold leading-snug mt-0.5">
            ولاية {{ settings.wilaya || '........' }}
          </p>
        </div>

        <!-- Symmetric 3-Column Row -->
        <div class="form-header-grid">
          <!-- Right Column: Association Info -->
          <div class="form-header-right">
            <div class="flex items-start gap-2">
              <img
                v-if="logoDataUri"
                :src="logoDataUri"
                alt="شعار الجمعية"
                class="h-11 w-11 object-contain border border-slate-400 rounded shrink-0 bg-white p-0.5"
              />
              <div
                v-if="headerLines.length > 0"
                class="text-[10.5px] leading-[1.45] text-black text-center"
              >
                <p
                  v-for="(line, lineIdx) in headerLines"
                  :key="lineIdx"
                  :style="lineIdx === 0 ? 'font-weight: 700; text-decoration: underline;' : ''"
                >
                  {{ line }}
                </p>
              </div>
              <div v-else class="text-[10.5px] leading-[1.45] text-black">
                <p class="font-extrabold text-[11.5px]">
                  {{ settings.org_name || 'الجمعية الخيرية' }}
                </p>
                <p v-if="settings.license_number">
                  <span class="font-bold">رقم الاعتماد:</span>
                  <span>{{ settings.license_number }}</span>
                </p>
                <p v-if="settings.address">
                  <span class="font-bold">العنوان:</span>
                  <span>{{ settings.address }}</span>
                </p>
                <p v-if="settings.phone" dir="ltr" class="text-right">
                  <span class="font-bold">الهاتف:</span>
                  <span>{{ settings.phone }}</span>
                </p>
              </div>
            </div>
          </div>

          <!-- Center Column: Oval Title -->
          <div class="form-header-center">
            <div class="form-title-oval">
              <h1 class="text-[15.5px] font-extrabold leading-tight">
                استمارة قفة رمضان
              </h1>
              <p class="text-[10.5px] font-bold leading-tight mt-0.5">
                {{ seasonName || 'رمضان 1447 هـ / 2026 م' }}
              </p>
            </div>
          </div>

          <!-- Left Column: Photo Box -->
          <div class="form-header-left">
            <div class="form-photo-box">
              <img
                v-if="!isBlankItem(fam) && getAvatarFor(fam)"
                :src="getAvatarFor(fam)"
                :alt="fam.full_name || 'صورة المستفيد'"
                class="w-full h-full object-cover"
              />
              <span v-else class="text-[11px] font-bold text-slate-600">صورة</span>
            </div>
          </div>
        </div>
      </header>

      <!-- Form Body -->
      <section class="form-body-fields">
        <!-- Row 1: Serial & NID -->
        <div class="form-row grid-2">
          <div class="form-field">
            <span class="form-label">رقم الملف:</span>
            <span v-if="!isBlankItem(fam) && fam.serial != null" class="form-value font-extrabold">
              #{{ fam.serial }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
          <div class="form-field">
            <span class="form-label">رقم بطاقة التعريف الوطنية:</span>
            <span v-if="!isBlankItem(fam) && fam.nid" class="form-value font-mono" dir="ltr">
              {{ fam.nid }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 2: Full Name & Phone -->
        <div class="form-row grid-2">
          <div class="form-field">
            <span class="form-label">الإسم واللقب:</span>
            <span v-if="!isBlankItem(fam) && fam.full_name" class="form-value font-extrabold">
              {{ fam.full_name }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
          <div class="form-field">
            <span class="form-label">رقم الهاتف:</span>
            <span v-if="!isBlankItem(fam) && fam.phone" class="form-value font-mono" dir="ltr">
              {{ fam.phone }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 3: Birth Date & Place -->
        <div class="form-row grid-birth">
          <div class="form-field">
            <span class="form-label">تاريخ ومكان الإزدياد:</span>
            <span class="form-dotted-line">&nbsp;</span>
          </div>
          <div class="form-field">
            <span class="form-label">بـ:</span>
            <span class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 4: Address / Neighborhood -->
        <div class="form-row">
          <div class="form-field">
            <span class="form-label">العنوان / الحي:</span>
            <span v-if="!isBlankItem(fam) && fam.neighborhood" class="form-value">
              {{ fam.neighborhood }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 5: Marital Status Checkboxes -->
        <div class="form-box-row">
          <span class="form-label shrink-0">الحالة العائلية:</span>
          <div class="form-checkbox-list">
            <span
              v-for="opt in MARITAL_OPTIONS"
              :key="opt.key"
              class="form-check-item"
            >
              <span class="form-check-symbol">
                {{ isMaritalChecked(fam, opt.key) ? '☑' : '☐' }}
              </span>
              <span :class="{ 'font-bold': isMaritalChecked(fam, opt.key) }">
                {{ opt.label }}
              </span>
            </span>
          </div>
        </div>

        <!-- Row 6: Social Cases Checkboxes (from socialCasesStore) -->
        <div class="form-box-row">
          <span class="form-label shrink-0">الحالة الاجتماعية:</span>
          <div v-if="socialCases && socialCases.length > 0" class="form-checkbox-list">
            <span
              v-for="c in socialCases"
              :key="c.id"
              class="form-check-item"
            >
              <span class="form-check-symbol">
                {{ hasSocialCase(fam, c) ? '☑' : '☐' }}
              </span>
              <span :class="{ 'font-bold': hasSocialCase(fam, c) }">
                {{ c.name }}
              </span>
            </span>
          </div>
          <span v-else class="form-dotted-line">&nbsp;</span>
        </div>

        <!-- Row 7: Father & Mother -->
        <div class="form-row grid-2">
          <div class="form-field">
            <span class="form-label">إسم الأب:</span>
            <span class="form-dotted-line">&nbsp;</span>
          </div>
          <div class="form-field">
            <span class="form-label">لقب وإسم الأم:</span>
            <span class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 8: Spouse -->
        <div class="form-row">
          <div class="form-field">
            <span class="form-label">لقب وإسم الزوج(ة):</span>
            <span class="form-dotted-line">&nbsp;</span>
          </div>
        </div>

        <!-- Row 9: Monthly Income & Members Count -->
        <div class="form-row grid-2">
          <div class="form-field">
            <span class="form-label">الدخل الشهري:</span>
            <span v-if="!isBlankItem(fam)" class="form-value font-bold">
              {{ formatIncome(fam.monthly_income) }}
            </span>
            <span v-else class="form-dotted-line">
              <span class="text-[10px] text-slate-600 float-left pl-1">دج</span>
            </span>
          </div>
          <div class="form-field">
            <span class="form-label">عدد أفراد الأسرة:</span>
            <span v-if="!isBlankItem(fam) && fam.members_count != null" class="form-value font-bold">
              {{ fam.members_count }}
            </span>
            <span v-else class="form-dotted-line">&nbsp;</span>
          </div>
        </div>
      </section>

      <!-- Dependents Table (10 numbered rows) -->
      <section class="form-table-section">
        <div class="form-table-title">
          قائمة أفراد الأسرة المقيمين تحت الكفالة
        </div>
        <table class="form-dependents-table">
          <thead>
            <tr>
              <th style="width: 7%;">الرقم</th>
              <th style="width: 26%;">اللقب والإسم</th>
              <th style="width: 14%;">تاريخ الميلاد</th>
              <th style="width: 13%;">صلة القرابة</th>
              <th style="width: 26%;">الوضعية (متمدرس / بطال / مرض مزمن / إعاقة)</th>
              <th style="width: 14%;">ملاحظات</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="num in DEPENDENT_ROWS" :key="num">
              <td class="text-center font-bold">{{ num }}</td>
              <td>&nbsp;</td>
              <td>&nbsp;</td>
              <td>&nbsp;</td>
              <td>&nbsp;</td>
              <td>&nbsp;</td>
            </tr>
          </tbody>
        </table>
      </section>

      <!-- Footer: Oath, Signature & Committee Strip -->
      <footer class="form-footer">
        <div class="form-signature-row">
          <p class="text-[11px] font-bold">
            أشهد بأن المعلومات المدونة أعلاه صحيحة والله شاهد على ذلك
          </p>
          <div class="text-center min-w-[140px]">
            <p class="text-[11px] font-bold">إمضاء المعني(ة)</p>
            <div class="h-8 border-b border-dotted border-slate-500 mt-1"></div>
          </div>
        </div>

        <!-- Committee Box Strip -->
        <div class="form-committee-box">
          <div class="form-committee-title">خانة خاصة بلجنة التوزيع</div>
          <div class="form-committee-grid">
            <div class="form-committee-cell">
              <span class="font-bold">رقم الملف:</span>
              <span v-if="!isBlankItem(fam) && fam.serial != null" class="font-extrabold">
                #{{ fam.serial }}
              </span>
              <span v-else class="form-dotted-line inline-block min-w-[42px]">&nbsp;</span>
            </div>
            <div class="form-committee-cell">
              <span class="font-bold">النقاط والفئة:</span>
              <span v-if="!isBlankItem(fam) && getTier(fam)" class="font-extrabold">
                {{ getScore(fam) }} ن — {{ getTier(fam).label }}
              </span>
              <span v-else class="form-dotted-line inline-block min-w-[60px]">&nbsp;</span>
            </div>
            <div class="form-committee-cell">
              <span class="font-bold">نوع القفة المستحقة:</span>
              <span v-if="!isBlankItem(fam) && getBasketTypeName(fam)" class="font-extrabold">
                {{ getBasketTypeName(fam) }}
              </span>
              <span v-else class="form-dotted-line inline-block min-w-[55px]">&nbsp;</span>
            </div>
            <div class="form-committee-cell form-stamp-cell">
              <span class="font-bold">الختم</span>
            </div>
          </div>
        </div>
      </footer>
    </article>
  </div>
</template>

<style scoped>
.official-form-page {
  width: 100%;
  box-sizing: border-box;
  background: #ffffff;
  color: #000000;
  padding: 12mm 14mm;
  font-size: 11px;
  line-height: 1.35;
  break-inside: avoid;
  page-break-inside: avoid;
}

.form-header {
  margin-bottom: 3.5mm;
  padding-bottom: 2.5mm;
  border-bottom: 1.5px solid #000000;
}

.form-header-republic {
  width: 100%;
  text-align: center;
  margin-bottom: 2.5mm;
}

.form-header-grid {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 3mm;
}

.form-header-right {
  text-align: right;
  justify-self: start;
}

.form-header-center {
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-self: center;
}

.form-title-oval {
  padding: 2.2mm 8mm;
  border: 4px double #000000;
  border-radius: 36px;
  background: #ffffff;
  display: inline-block;
  min-width: 68mm;
}

.form-header-left {
  display: flex;
  justify-content: flex-end;
  justify-self: end;
}

.form-photo-box {
  width: 25mm;
  height: 31mm;
  border: 1.2px solid #000000;
  border-radius: 8px;
  background: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  flex-shrink: 0;
}

.form-body-fields {
  display: flex;
  flex-direction: column;
  gap: 2.3mm;
  margin-bottom: 3.5mm;
}

.form-row {
  display: flex;
  align-items: baseline;
  gap: 4mm;
  min-height: 6.2mm;
}

.form-row.grid-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 5mm;
}

.form-row.grid-birth {
  display: grid;
  grid-template-columns: 1.25fr 1fr;
  gap: 4mm;
}

.form-field {
  display: flex;
  align-items: baseline;
  gap: 2mm;
  min-width: 0;
  width: 100%;
}

.form-label {
  font-weight: 800;
  font-size: 11px;
  color: #000000;
  white-space: nowrap;
}

.form-value {
  flex: 1;
  border-bottom: 1px dotted #334155;
  padding: 0 1.5mm 0.4mm 1.5mm;
  font-size: 11.5px;
  color: #000000;
  min-height: 5mm;
}

.form-dotted-line {
  flex: 1;
  border-bottom: 1px dotted #334155;
  min-height: 4.5mm;
  display: inline-block;
}

.form-box-row {
  display: flex;
  align-items: flex-start;
  gap: 2.5mm;
  padding: 1.8mm 2.5mm;
  border: 1px solid #334155;
  border-radius: 4px;
  background: #ffffff;
}

.form-checkbox-list {
  display: flex;
  flex-wrap: wrap;
  gap: 1.2mm 3.5mm;
  font-size: 10.5px;
  line-height: 1.4;
}

.form-check-item {
  display: inline-flex;
  align-items: center;
  gap: 1mm;
  white-space: nowrap;
}

.form-check-symbol {
  font-size: 13px;
  line-height: 1;
  font-family: 'Segoe UI Symbol', 'DejaVu Sans', sans-serif;
}

.form-table-section {
  margin-bottom: 3.5mm;
}

.form-table-title {
  text-align: center;
  font-weight: 800;
  font-size: 11.5px;
  padding: 1.4mm 2mm;
  border: 1px solid #334155;
  border-bottom: none;
  background: #f1f5f9;
}

.form-dependents-table {
  width: 100%;
  border-collapse: collapse;
  table-layout: fixed;
  font-size: 10px;
}

.form-dependents-table thead th {
  border: 1px solid #334155;
  background: #f1f5f9;
  padding: 1.6mm 1mm;
  text-align: center;
  font-weight: 800;
  line-height: 1.25;
}

.form-dependents-table tbody td {
  border: 1px solid #334155;
  height: 8.6mm;
  padding: 0 1.5mm;
  vertical-align: middle;
}

.form-footer {
  break-inside: avoid;
  page-break-inside: avoid;
}

.form-signature-row {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 6mm;
  padding: 2mm 2mm 1.5mm 2mm;
  margin-bottom: 2.5mm;
}

.form-committee-box {
  border: 1.2px solid #000000;
  border-radius: 4px;
  overflow: hidden;
  background: #ffffff;
}

.form-committee-title {
  background: #f1f5f9;
  border-bottom: 1px solid #334155;
  padding: 0.9mm 2.5mm;
  font-size: 10px;
  font-weight: 800;
  text-align: right;
}

.form-committee-grid {
  display: grid;
  grid-template-columns: 0.9fr 1.25fr 1.2fr 0.7fr;
  align-items: stretch;
}

.form-committee-cell {
  display: flex;
  align-items: center;
  gap: 1.5mm;
  padding: 2.2mm 2mm;
  font-size: 10px;
  border-left: 1px solid #334155;
  min-height: 12mm;
}

.form-committee-cell:last-child {
  border-left: none;
}

.form-stamp-cell {
  justify-content: center;
  align-items: flex-start;
  padding-top: 1.4mm;
  color: #475569;
}
</style>
