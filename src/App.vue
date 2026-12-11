<script setup>
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import ChangeRow from './ChangeRow.vue'
import RepoPicker from './RepoPicker.vue'
import Segmented from './Segmented.vue'
import ThemeSwitch from './ThemeSwitch.vue'
import Help from './Help.vue'
import { lang, setLang, t } from './i18n.js'

const ranges = computed(() => [
  { value: '', label: t.value.uncommitted },
  { value: 'HEAD~1', label: t.value.lastCommit },
  { value: 'HEAD~5', label: t.value.last5 },
  { value: 'main', label: t.value.sinceMain },
])
const languages = [{ value: 'en', label: 'EN' }, { value: 'es', label: 'ES' }]
const tabs = computed(() => [{ value: 'changes', label: t.value.changes }, { value: 'help', label: t.value.help }])
const tab = ref('changes')
const language = computed({ get: () => lang.value, set: setLang })
const message = computed(() =>
  error.value === 'sem-not-found' ? t.value.noSem : error.value === 'bad-ref' ? t.value.badRef : error.value)
const repo = ref(localStorage.getItem('repo') ?? '')
const base = ref('')
const filter = ref('')
const docs = ref(true)
const changes = ref([])
const dates = ref({})
const error = ref('')
const updated = ref('')
let timer, turn = 0, last = ''

async function poll() {
  clearTimeout(timer)
  const mine = ++turn
  if (!repo.value) return
  try {
    const out = await invoke('sem_diff', { repo: repo.value, base: base.value })
    if (mine !== turn) return
    if (out !== last) {
      last = out
      const start = out.indexOf('{')
      changes.value = start < 0 ? [] : JSON.parse(out.slice(start)).changes ?? []
    }
    const paths = [...new Set(changes.value.map(c => c.filePath))]
    const found = await invoke('file_dates', { repo: repo.value, base: base.value, files: paths })
    if (mine !== turn) return
    dates.value = found
    error.value = ''
    updated.value = new Date().toLocaleTimeString(lang.value)
  } catch (e) {
    if (mine !== turn) return
    error.value = String(e)
    changes.value = []
    last = ''
  }
  timer = setTimeout(poll, 3000)
}

watch([repo, base], () => { changes.value = []; updated.value = ''; last = ''; poll() })
onMounted(poll)
onUnmounted(() => clearTimeout(timer))

const files = computed(() => {
  const text = filter.value.toLowerCase()
  const groups = new Map()
  for (const c of changes.value) {
    if (!docs.value && c.filePath.endsWith('.md')) continue
    if (!(c.filePath + ' ' + c.entityName).toLowerCase().includes(text)) continue
    if (!groups.has(c.filePath)) groups.set(c.filePath, [])
    groups.get(c.filePath).push(c)
  }
  // Newest first.
  return [...groups].sort(([a], [b]) => (dates.value[b] ?? 0) - (dates.value[a] ?? 0))
})
const when = file => dates.value[file]
  ? new Date(dates.value[file] * 1000).toLocaleString(lang.value, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
  : ''
</script>

<template>
  <header>
    <div class="bar">
      <RepoPicker v-model="repo" />
      <Segmented v-model="tab" :options="tabs" :label="t.tabs" />
      <span id="status">{{ error ? t.error : updated ? `${changes.length} ${t.entities} · ${updated}` : '' }}</span>
      <Segmented v-model="language" :options="languages" :label="t.language" />
      <ThemeSwitch />
    </div>
    <div v-if="tab === 'changes'" class="bar">
      <Segmented v-model="base" :options="ranges" :label="t.range" />
      <input v-model="filter" type="search" :placeholder="t.filter">
      <label><input v-model="docs" type="checkbox"> {{ t.docs }}</label>
    </div>
  </header>
  <main>
    <Help v-if="tab === 'help'" />
    <template v-else>
      <p v-if="!repo">{{ t.pickFirst }}</p>
      <p v-else-if="error">{{ message }}</p>
      <p v-else-if="updated && !files.length">{{ t.empty }}</p>
      <template v-for="[file, list] in files" :key="file">
        <h2><span>{{ file }}</span><time>{{ when(file) }}</time></h2>
        <ChangeRow v-for="c in list" :key="c.entityId" :change="c" />
      </template>
    </template>
  </main>
  <footer>{{ t.by }} · <span>hola@bitworkers.es</span></footer>
</template>
