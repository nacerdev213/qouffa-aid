/**
 * Single source of truth for Priority Scoring & Eligibility Categories.
 * Matches docs/SCORING_SYSTEM.md verbatim.
 */

export function getMembersBonus(membersCount) {
  const count = Number(membersCount) || 0
  if (count >= 7) return 15
  if (count >= 5) return 8
  if (count >= 3) return 4
  return 0
}

export function getIncomeBonus(monthlyIncome) {
  const income = Number(monthlyIncome) || 0
  if (income <= 0) return 15
  if (income < 15000) return 10
  if (income < 25000) return 5
  return 0
}

export function calculatePriorityScore(family, socialCases = []) {
  if (!family) return 0

  const pointsById = new Map()
  for (const c of socialCases) {
    if (c && c.id != null) {
      pointsById.set(c.id, Number(c.points) || 0)
    }
  }

  let casesSum = 0
  if (Array.isArray(family.case_ids)) {
    for (const cid of family.case_ids) {
      casesSum += pointsById.get(cid) || 0
    }
  }

  return (
    casesSum +
    getMembersBonus(family.members_count) +
    getIncomeBonus(family.monthly_income)
  )
}

export const PRIORITY_TIERS = [
  {
    code: 'critical',
    label: 'أولوية حرجة (فئة أ)',
    shortLabel: 'حرجة (أ)',
    min: 70,
    badgeClass: 'bg-rose-100 text-rose-800 border-rose-200',
  },
  {
    code: 'high',
    label: 'أولوية عالية (فئة ب)',
    shortLabel: 'عالية (ب)',
    min: 45,
    badgeClass: 'bg-amber-100 text-amber-800 border-amber-200',
  },
  {
    code: 'medium',
    label: 'أولوية متوسطة (فئة ج)',
    shortLabel: 'متوسطة (ج)',
    min: 25,
    badgeClass: 'bg-sky-100 text-sky-800 border-sky-200',
  },
  {
    code: 'normal',
    label: 'أولوية عادية (فئة د)',
    shortLabel: 'عادية (د)',
    min: 0,
    badgeClass: 'bg-slate-100 text-slate-700 border-slate-200',
  },
]

export function getPriorityTier(score) {
  const s = Number(score) || 0
  if (s >= 70) {
    return {
      code: 'critical',
      label: 'أولوية حرجة (فئة أ)',
      badgeClass: 'bg-rose-100 text-rose-800 border-rose-200',
    }
  }
  if (s >= 45) {
    return {
      code: 'high',
      label: 'أولوية عالية (فئة ب)',
      badgeClass: 'bg-amber-100 text-amber-800 border-amber-200',
    }
  }
  if (s >= 25) {
    return {
      code: 'medium',
      label: 'أولوية متوسطة (فئة ج)',
      badgeClass: 'bg-sky-100 text-sky-800 border-sky-200',
    }
  }
  return {
    code: 'normal',
    label: 'أولوية عادية (فئة د)',
    badgeClass: 'bg-slate-100 text-slate-700 border-slate-200',
  }
}

export const CASE_COLOR_META = {
  purple: {
    label: 'بنفسجي',
    badge: 'bg-purple-50 text-purple-800 border-purple-200',
    dot: 'bg-purple-500',
    accent: 'border-r-purple-500',
  },
  indigo: {
    label: 'نيلي',
    badge: 'bg-indigo-50 text-indigo-800 border-indigo-200',
    dot: 'bg-indigo-500',
    accent: 'border-r-indigo-500',
  },
  rose: {
    label: 'وردي داكن',
    badge: 'bg-rose-50 text-rose-800 border-rose-200',
    dot: 'bg-rose-500',
    accent: 'border-r-rose-500',
  },
  amber: {
    label: 'كهرماني',
    badge: 'bg-amber-50 text-amber-800 border-amber-200',
    dot: 'bg-amber-500',
    accent: 'border-r-amber-500',
  },
  orange: {
    label: 'برتقالي',
    badge: 'bg-orange-50 text-orange-800 border-orange-200',
    dot: 'bg-orange-500',
    accent: 'border-r-orange-500',
  },
  teal: {
    label: 'تركوازي',
    badge: 'bg-teal-50 text-teal-800 border-teal-200',
    dot: 'bg-teal-500',
    accent: 'border-r-teal-500',
  },
  pink: {
    label: 'وردي',
    badge: 'bg-pink-50 text-pink-800 border-pink-200',
    dot: 'bg-pink-500',
    accent: 'border-r-pink-500',
  },
  emerald: {
    label: 'زمردي',
    badge: 'bg-emerald-50 text-emerald-800 border-emerald-200',
    dot: 'bg-emerald-500',
    accent: 'border-r-emerald-500',
  },
  sky: {
    label: 'سماوي',
    badge: 'bg-sky-50 text-sky-800 border-sky-200',
    dot: 'bg-sky-500',
    accent: 'border-r-sky-500',
  },
  slate: {
    label: 'رمادي',
    badge: 'bg-slate-100 text-slate-700 border-slate-200',
    dot: 'bg-slate-500',
    accent: 'border-r-slate-500',
  },
}

export function getCaseColorMeta(color) {
  return CASE_COLOR_META[color] || CASE_COLOR_META.emerald
}
