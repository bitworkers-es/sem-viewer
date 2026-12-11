<script setup>
import { computed, ref, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import Segmented from './Segmented.vue'
import { t } from './i18n.js'

const options = computed(() => ['system', 'light', 'dark'].map(value => ({ value, label: t.value[value] })))
const theme = ref(localStorage.getItem('theme') ?? 'system')

watch(theme, value => {
  localStorage.setItem('theme', value)
  if (value === 'system') delete document.documentElement.dataset.theme
  else document.documentElement.dataset.theme = value
  // La barra de título acompaña al tema; null = el del sistema.
  getCurrentWindow().setTheme(value === 'system' ? null : value)
}, { immediate: true })
</script>

<template>
  <Segmented v-model="theme" :options="options" :label="t.theme" />
</template>
