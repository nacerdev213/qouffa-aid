import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useSocialCasesStore } from './socialCasesStore'
import { usePriorityTiersStore } from './priorityTiersStore'
import { calculatePriorityScore, getPriorityTier } from '../utils/scoring'

export const useFamiliesStore = defineStore('families', () => {
  const families = ref([])
  const loading = ref(false)
  const saving = ref(false)
  const error = ref('')

  // Reactive avatar cache: filename -> data URI
  const avatarCache = ref({})
  const loadingAvatars = new Set()

  // Filters & sorting
  const searchQuery = ref('')
  const neighborhoodFilter = ref('all')
  const statusFilter = ref('all')
  const socialCaseFilter = ref('all')
  const priorityTierFilter = ref('all')
  const sortBy = ref('serial_asc') // serial_asc | serial_desc | name_asc | members_desc | priority_desc

  // Gap report state
  const gapReport = ref({ missing: [], duplicates: [] })
  const checkingGaps = ref(false)

  const neighborhoods = computed(() => {
    const set = new Set()
    for (const f of families.value) {
      if (f.neighborhood && f.neighborhood.trim()) {
        set.add(f.neighborhood.trim())
      }
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b, 'ar'))
  })

  const suggestedSerial = computed(() => {
    if (families.value.length === 0) return 1
    let max = 0
    for (const f of families.value) {
      if (f.serial > max) max = f.serial
    }
    return max + 1
  })

  const filteredFamilies = computed(() => {
    const socialCasesStore = useSocialCasesStore()
    const priorityTiersStore = usePriorityTiersStore()
    const socialCases = socialCasesStore.cases
    const activeTiers = priorityTiersStore.activeTiers
    const q = searchQuery.value.trim().toLowerCase()
    const hood = neighborhoodFilter.value
    const st = statusFilter.value
    const caseId = socialCaseFilter.value
    const tierCode = priorityTierFilter.value

    const list = families.value.filter((f) => {
      if (hood !== 'all' && f.neighborhood !== hood) return false
      if (st !== 'all' && f.distribution_status !== st) return false
      if (caseId !== 'all') {
        if (!Array.isArray(f.case_ids) || !f.case_ids.includes(caseId)) return false
      }
      if (tierCode !== 'all') {
        const score = calculatePriorityScore(f, socialCases)
        if (getPriorityTier(score, activeTiers).code !== tierCode) return false
      }
      if (!q) return true
      return (
        (f.full_name || '').toLowerCase().includes(q) ||
        String(f.serial ?? '').includes(q) ||
        (f.nid || '').toLowerCase().includes(q) ||
        (f.phone || '').toLowerCase().includes(q) ||
        (f.neighborhood || '').toLowerCase().includes(q)
      )
    })

    const sorted = [...list]
    if (sortBy.value === 'serial_asc') {
      sorted.sort((a, b) => a.serial - b.serial)
    } else if (sortBy.value === 'serial_desc') {
      sorted.sort((a, b) => b.serial - a.serial)
    } else if (sortBy.value === 'name_asc') {
      sorted.sort((a, b) => (a.full_name || '').localeCompare(b.full_name || '', 'ar'))
    } else if (sortBy.value === 'members_desc') {
      sorted.sort((a, b) => b.members_count - a.members_count)
    } else if (sortBy.value === 'priority_desc') {
      sorted.sort((a, b) => {
        const diff =
          calculatePriorityScore(b, socialCases) - calculatePriorityScore(a, socialCases)
        return diff !== 0 ? diff : a.serial - b.serial
      })
    }
    return sorted
  })

  async function loadAvatar(filename) {
    const key = (filename || '').trim()
    if (!key) return ''
    if (avatarCache.value[key]) return avatarCache.value[key]
    if (loadingAvatars.has(key)) return ''
    loadingAvatars.add(key)
    try {
      const dataUri = await invoke('get_avatar_base64', { filename: key })
      if (dataUri) {
        avatarCache.value[key] = dataUri
      }
      return dataUri || ''
    } catch {
      return ''
    } finally {
      loadingAvatars.delete(key)
    }
  }

  function setAvatarCache(filename, dataUri) {
    const key = (filename || '').trim()
    if (key && dataUri) {
      avatarCache.value[key] = dataUri
    }
  }

  function removeAvatarCache(filename) {
    const key = (filename || '').trim()
    if (key && avatarCache.value[key]) {
      const next = { ...avatarCache.value }
      delete next[key]
      avatarCache.value = next
    }
  }

  async function fetchFamilies(seasonId) {
    if (!seasonId) {
      families.value = []
      return []
    }
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('list_families', { seasonId })
      families.value = Array.isArray(data) ? data : []
      return families.value
    } catch (err) {
      error.value = String(err)
      families.value = []
      return []
    } finally {
      loading.value = false
    }
  }

  async function upsertFamily(payload) {
    saving.value = true
    error.value = ''
    try {
      const saved = await invoke('upsert_family', { payload })
      const idx = families.value.findIndex((f) => f.id === saved.id)
      if (idx >= 0) {
        families.value[idx] = saved
      } else {
        families.value.push(saved)
      }
      return { ok: true, data: saved }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  async function deleteFamily(id) {
    error.value = ''
    try {
      await invoke('delete_family', { id })
      families.value = families.value.filter((f) => f.id !== id)
      return { ok: true }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function deliverFamily({
    id,
    basket_type_id = '',
    baskets_count = 1,
    delivered_at = '',
    delivered_to = '',
  }) {
    saving.value = true
    error.value = ''
    try {
      const saved = await invoke('deliver_family', {
        id,
        basketTypeId: String(basket_type_id || '').trim(),
        basketsCount: Number(baskets_count) || 1,
        deliveredAt: String(delivered_at || '').trim(),
        deliveredTo: String(delivered_to || '').trim(),
      })
      const idx = families.value.findIndex((f) => f.id === saved.id)
      if (idx >= 0) {
        families.value[idx] = saved
      }
      return { ok: true, data: saved }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  async function bulkUpdateStatus(ids, status, deliveredAt = null) {
    if (!Array.isArray(ids) || ids.length === 0) return { ok: true, count: 0 }
    error.value = ''
    try {
      const count = await invoke('bulk_update_status', {
        ids,
        status,
        deliveredAt: deliveredAt || null,
      })
      const idSet = new Set(ids)
      const nowIso = deliveredAt || new Date().toISOString().slice(0, 16).replace('T', ' ')
      families.value = families.value.map((f) => {
        if (!idSet.has(f.id)) return f
        return {
          ...f,
          distribution_status: status,
          delivered_at: status === 'delivered' ? nowIso : '',
          delivered_to: status === 'delivered' ? f.delivered_to : '',
          delivered_basket_type_id: status === 'delivered' ? f.delivered_basket_type_id : '',
          delivered_baskets_count: status === 'delivered' ? f.delivered_baskets_count : 0,
        }
      })
      return { ok: true, count }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function checkSerialGaps(seasonId) {
    if (!seasonId) return { missing: [], duplicates: [] }
    checkingGaps.value = true
    error.value = ''
    try {
      const report = await invoke('check_serial_gaps', { seasonId })
      gapReport.value = report || { missing: [], duplicates: [] }
      return { ok: true, data: gapReport.value }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      checkingGaps.value = false
    }
  }

  async function renumberSerials(seasonId) {
    if (!seasonId) return { ok: false, error: 'الموسم النشط غير محدد.' }
    checkingGaps.value = true
    error.value = ''
    try {
      const count = await invoke('renumber_serials', { seasonId })
      await fetchFamilies(seasonId)
      const report = await checkSerialGaps(seasonId)
      return { ok: true, count, report: report.data }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      checkingGaps.value = false
    }
  }

  async function bulkImportFamilies(seasonId, rows) {
    if (!seasonId) return { ok: false, error: 'الموسم النشط غير محدد.' }
    if (!Array.isArray(rows) || rows.length === 0) {
      return { ok: true, data: { inserted: 0, skipped: 0, errors: [] } }
    }
    saving.value = true
    error.value = ''
    try {
      const report = await invoke('bulk_import_families', { seasonId, rows })
      await fetchFamilies(seasonId)
      return { ok: true, data: report }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  function resetFilters() {
    searchQuery.value = ''
    neighborhoodFilter.value = 'all'
    statusFilter.value = 'all'
    socialCaseFilter.value = 'all'
    priorityTierFilter.value = 'all'
    sortBy.value = 'serial_asc'
  }

  return {
    families,
    loading,
    saving,
    error,
    avatarCache,
    searchQuery,
    neighborhoodFilter,
    statusFilter,
    socialCaseFilter,
    priorityTierFilter,
    sortBy,
    gapReport,
    checkingGaps,
    neighborhoods,
    suggestedSerial,
    filteredFamilies,
    fetchFamilies,
    upsertFamily,
    deliverFamily,
    deleteFamily,
    bulkUpdateStatus,
    bulkImportFamilies,
    checkSerialGaps,
    renumberSerials,
    resetFilters,
    loadAvatar,
    setAvatarCache,
    removeAvatarCache,
  }
})
