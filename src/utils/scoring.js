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

export const TIER_COLOR_META = {
  rose: {
    label: 'وردي داكن (حرج)',
    badgeClass: 'bg-rose-100 text-rose-800 border-rose-200',
    dot: 'bg-rose-500',
    accent: 'border-r-rose-500',
    chartColor: '#e11d48',
  },
  amber: {
    label: 'كهرماني (عالٍ)',
    badgeClass: 'bg-amber-100 text-amber-800 border-amber-200',
    dot: 'bg-amber-500',
    accent: 'border-r-amber-500',
    chartColor: '#f59e0b',
  },
  sky: {
    label: 'سماوي (متوسط)',
    badgeClass: 'bg-sky-100 text-sky-800 border-sky-200',
    dot: 'bg-sky-500',
    accent: 'border-r-sky-500',
    chartColor: '#0284c7',
  },
  emerald: {
    label: 'زمردي',
    badgeClass: 'bg-emerald-100 text-emerald-800 border-emerald-200',
    dot: 'bg-emerald-500',
    accent: 'border-r-emerald-500',
    chartColor: '#10b981',
  },
  purple: {
    label: 'بنفسجي',
    badgeClass: 'bg-purple-100 text-purple-800 border-purple-200',
    dot: 'bg-purple-500',
    accent: 'border-r-purple-500',
    chartColor: '#9333ea',
  },
  slate: {
    label: 'رمادي (عادي)',
    badgeClass: 'bg-slate-100 text-slate-700 border-slate-200',
    dot: 'bg-slate-500',
    accent: 'border-r-slate-500',
    chartColor: '#94a3b8',
  },
}

export function getTierColorMeta(color) {
  return TIER_COLOR_META[color] || TIER_COLOR_META.slate
}

export const DEFAULT_PRIORITY_TIERS = [
  {
    id: 'critical',
    name: 'أولوية حرجة (فئة أ)',
    min_score: 70,
    color: 'rose',
    sort_order: 1,
  },
  {
    id: 'high',
    name: 'أولوية عالية (فئة ب)',
    min_score: 45,
    color: 'amber',
    sort_order: 2,
  },
  {
    id: 'medium',
    name: 'أولوية متوسطة (فئة ج)',
    min_score: 25,
    color: 'sky',
    sort_order: 3,
  },
  {
    id: 'normal',
    name: 'أولوية عادية (فئة د)',
    min_score: 0,
    color: 'slate',
    sort_order: 4,
  },
]

export function normalizeTier(tier) {
  const colorMeta = getTierColorMeta(tier?.color)
  const id = String(tier?.id ?? tier?.code ?? 'normal')
  const name = String(tier?.name ?? tier?.label ?? '')
  const minScore = Number(tier?.min_score ?? tier?.min ?? 0) || 0
  const color = tier?.color && TIER_COLOR_META[tier.color] ? tier.color : 'slate'
  const sortOrder = Number(tier?.sort_order) || 0
  return {
    id,
    code: id,
    name,
    label: name,
    min_score: minScore,
    min: minScore,
    color,
    sort_order: sortOrder,
    badgeClass: colorMeta.badgeClass,
    dot: colorMeta.dot,
    accent: colorMeta.accent,
    chartColor: colorMeta.chartColor,
  }
}

export const PRIORITY_TIERS = DEFAULT_PRIORITY_TIERS.map(normalizeTier)

export function getPriorityTier(score, tiers = null) {
  const s = Number(score) || 0
  const source = Array.isArray(tiers) && tiers.length > 0 ? tiers : DEFAULT_PRIORITY_TIERS
  const sorted = [...source].sort((a, b) => {
    const diff = (Number(b.min_score ?? b.min) || 0) - (Number(a.min_score ?? a.min) || 0)
    if (diff !== 0) return diff
    return (Number(a.sort_order) || 0) - (Number(b.sort_order) || 0)
  })

  for (const raw of sorted) {
    const min = Number(raw.min_score ?? raw.min) || 0
    if (s >= min) {
      return normalizeTier(raw)
    }
  }

  return normalizeTier(sorted[sorted.length - 1])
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
