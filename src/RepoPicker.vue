<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { t } from './i18n.js'

const repo = defineModel({ type: String, required: true })
const shown = ref(false)
const root = ref(null)
const stored = JSON.parse(localStorage.getItem('recent') ?? '[]')
const recent = ref(repo.value && !stored.includes(repo.value) ? [repo.value, ...stored] : stored)

const name = path => path.split(/[\\/]/).filter(Boolean).pop() ?? path
const short = path => path.replace(/^(\/Users\/|\/home\/|[A-Za-z]:\\Users\\)[^/\\]+/, '~')
const others = computed(() => recent.value.filter(p => p !== repo.value))

function save(list) {
  recent.value = list.slice(0, 8)
  localStorage.setItem('recent', JSON.stringify(recent.value))
}

function select(path) {
  shown.value = false
  save([path, ...recent.value.filter(p => p !== path)])
  localStorage.setItem('repo', path)
  repo.value = path
}

async function browse() {
  shown.value = false
  const dir = await open({ directory: true, title: t.value.chooseTitle })
  if (dir) select(dir)
}

const forget = path => save(recent.value.filter(p => p !== path))
const outside = e => { if (!root.value.contains(e.target)) shown.value = false }
const escape = e => { if (e.key === 'Escape') shown.value = false }
onMounted(() => { document.addEventListener('pointerdown', outside); document.addEventListener('keydown', escape) })
onUnmounted(() => { document.removeEventListener('pointerdown', outside); document.removeEventListener('keydown', escape) })
</script>

<template>
  <div ref="root" class="picker">
    <button class="current" :aria-expanded="shown" @click="shown = !shown">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6a2 2 0 0 1 2-2h4l2 3h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>
      <span class="text">
        <strong>{{ repo ? name(repo) : t.openRepo }}</strong>
        <small>{{ repo ? short(repo) : t.none }}</small>
      </span>
      <span class="chevron">▾</span>
    </button>
    <div v-if="shown" class="menu">
      <p v-if="others.length">{{ t.recent }}</p>
      <div v-for="path in others" :key="path" class="item">
        <button @click="select(path)"><strong>{{ name(path) }}</strong><small>{{ short(path) }}</small></button>
        <button class="forget" :title="t.forget" @click="forget(path)">×</button>
      </div>
      <button class="browse" @click="browse">{{ t.other }}</button>
    </div>
  </div>
</template>
