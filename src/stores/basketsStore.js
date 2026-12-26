import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useSeasonsStore } from './seasonsStore'
import { useFamiliesStore } from './familiesStore'
import { useSocialCasesStore } from './socialCasesStore'
import { calculatePriorityScore } from '../utils/scoring'

export const BASKET_PERIOD_LABELS = {
  weekly: 'أسبوعية',
  biweekly: 'نصف شهرية',
  monthly: 'شهرية',
}

export function getDefaultCyclesForPeriod(period) {
  if (period === 'weekly') return 4
  if (period === 'biweekly') return 2
  return 1
}

export function getBasketPeriodLabel(period) {
  return BASKET_PERIOD_LABELS[period] || 'شهرية'
}

export const useBasketsStore = defineStore('baskets', () => {
  const basketTypes = ref([])
  const loading = ref(false)
  const saving = ref(false)
  const error = ref('')

  const seasonsStore = useSeasonsStore()
  const familiesStore = useFamiliesStore()
  const socialCasesStore = useSocialCasesStore()

  const activePeriod = computed(() => {
    const p = seasonsStore.activeSeason?.basket_period
    return p === 'weekly' || p === 'biweekly' || p === 'monthly' ? p : 'monthly'
  })

  const activeCycles = computed(() => {
    const c = Number(seasonsStore.activeSeason?.cycles_count)
    return Number.isFinite(c) && c >= 1 ? Math.floor(c) : 1
  })

  const activePeriodLabel = computed(() => getBasketPeriodLabel(activePeriod.value))

  // Eligible families exclude rejected
  const eligibleFamilies = computed(() => {
    const cases = socialCasesStore.cases
    return familiesStore.families
      .filter((f) => f.distribution_status !== 'rejected')
      .map((f) => ({
        ...f,
        score: calculatePriorityScore(f, cases),
      }))
  })

  const basketAnalytics = computed(() => {
    const cycles = activeCycles.value
    const eligible = eligibleFamilies.value
    const allFamilies = familiesStore.families

    // Sum actually delivered baskets per basket_type_id
    const deliveredByType = new Map()
    for (const f of allFamilies) {
      if (f.distribution_status !== 'delivered') continue
      const btId = String(f.delivered_basket_type_id || '').trim()
      if (!btId) continue
      const cnt = Math.max(0, Number(f.delivered_baskets_count) || 0)
      deliveredByType.set(btId, (deliveredByType.get(btId) || 0) + cnt)
    }

    return basketTypes.value.map((bt) => {
      const min = Number(bt.min_members) || 1
      const max = Number(bt.max_members) || min
      const available = Math.max(0, Number(bt.available_qty) || 0)
      const delivered_qty = deliveredByType.get(bt.id) || 0
      const remaining_qty = available - delivered_qty
      const is_over_distributed = remaining_qty < 0

      const matched = eligible
        .filter((f) => {
          const count = Number(f.members_count) || 0
          return count >= min && count <= max
        })
        .sort((a, b) => {
          if (b.score !== a.score) return b.score - a.score
          return (Number(a.serial) || 0) - (Number(b.serial) || 0)
        })

      const matched_families = matched.length
      const needed_per_cycle = matched_families
      const total_needed = matched_families * cycles
      const balance = available - total_needed
      const coverage_pct =
        total_needed > 0 ? Math.min(100, (available / total_needed) * 100) : 100
      const raw_coverage_pct =
        total_needed > 0 ? (available / total_needed) * 100 : 100

      let coverable_families = matched_families
      let score_threshold = null
      let uncovered_in_tier = 0

      if (balance < 0) {
        coverable_families = cycles > 0 ? Math.floor(available / cycles) : 0
        uncovered_in_tier = Math.max(0, matched_families - coverable_families)
        if (coverable_families > 0 && coverable_families <= matched.length) {
          score_threshold = matched[coverable_families - 1].score
        } else {
          score_threshold = null
        }
      }

      return {
        ...bt,
        matched_families,
        needed_per_cycle,
        total_needed,
        available_qty: available,
        delivered_qty,
        remaining_qty,
        is_over_distributed,
        balance,
        coverage_pct,
        raw_coverage_pct,
        has_deficit: balance < 0,
        coverable_families,
        uncovered_in_tier,
        score_threshold,
      }
    })
  })

  function findBasketTypeForMembers(membersCount) {
    const count = Number(membersCount) || 0
    return (
      basketTypes.value.find(
        (bt) => count >= Number(bt.min_members) && count <= Number(bt.max_members)
      ) || null
    )
  }

  const uncoveredFamilies = computed(() => {
    const types = basketTypes.value
    if (types.length === 0) return eligibleFamilies.value
    return eligibleFamilies.value.filter((f) => {
      const count = Number(f.members_count) || 0
      return !types.some(
        (bt) => count >= Number(bt.min_members) && count <= Number(bt.max_members)
      )
    })
  })

  const summary = computed(() => {
    let total_available = 0
    let total_needed = 0
    let total_matched = 0
    let total_delivered = 0

    for (const item of basketAnalytics.value) {
      total_available += item.available_qty
      total_needed += item.total_needed
      total_matched += item.matched_families
      total_delivered += item.delivered_qty
    }

    const total_balance = total_available - total_needed
    const total_remaining = total_available - total_delivered
    const coverage_pct =
      total_needed > 0 ? (total_available / total_needed) * 100 : 100
    const has_any_deficit = basketAnalytics.value.some((i) => i.has_deficit)
    const has_over_distribution = basketAnalytics.value.some((i) => i.is_over_distributed)

    return {
      total_available,
      total_needed,
      total_delivered,
      total_remaining,
      total_balance,
      coverage_pct,
      total_matched,
      total_eligible: eligibleFamilies.value.length,
      uncovered_count: uncoveredFamilies.value.length,
      has_any_deficit,
      has_over_distribution,
      types_count: basketTypes.value.length,
    }
  })

  async function fetchBasketTypes(seasonId) {
    const sid = seasonId || seasonsStore.activeSeasonId
    if (!sid) {
      basketTypes.value = []
      return []
    }
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('list_basket_types', { seasonId: sid })
      basketTypes.value = Array.isArray(data) ? data : []
      return basketTypes.value
    } catch (err) {
      error.value = String(err)
      basketTypes.value = []
      return []
    } finally {
      loading.value = false
    }
  }

  async function upsertBasketType(payload) {
    saving.value = true
    error.value = ''
    try {
      const saved = await invoke('upsert_basket_type', {
        payload: {
          id: payload.id || null,
          season_id: payload.season_id || seasonsStore.activeSeasonId,
          name: String(payload.name || '').trim(),
          min_members: Number(payload.min_members),
          max_members: Number(payload.max_members),
          available_qty: Number(payload.available_qty) || 0,
          sort_order: payload.sort_order ?? null,
        },
      })
      await fetchBasketTypes(saved.season_id)
      return { ok: true, data: saved }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  async function deleteBasketType(id) {
    error.value = ''
    try {
      await invoke('delete_basket_type', { id })
      basketTypes.value = basketTypes.value.filter((bt) => bt.id !== id)
      return { ok: true }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function duplicateFromSeason(sourceSeasonId, targetSeasonId) {
    saving.value = true
    error.value = ''
    try {
      const inserted = await invoke('duplicate_baskets_from_season', {
        sourceSeasonId,
        targetSeasonId: targetSeasonId || seasonsStore.activeSeasonId,
      })
      await fetchBasketTypes(targetSeasonId || seasonsStore.activeSeasonId)
      return { ok: true, count: inserted }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  return {
    basketTypes,
    loading,
    saving,
    error,
    activePeriod,
    activeCycles,
    activePeriodLabel,
    eligibleFamilies,
    basketAnalytics,
    uncoveredFamilies,
    summary,
    findBasketTypeForMembers,
    fetchBasketTypes,
    upsertBasketType,
    deleteBasketType,
    duplicateFromSeason,
  }
})
