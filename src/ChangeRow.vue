<script setup>
import { computed, ref } from 'vue'
import { lineDiff } from './lineDiff.js'

const props = defineProps({ change: { type: Object, required: true } })
const open = ref(false)
const lines = computed(() => open.value ? lineDiff(props.change.beforeContent ?? '', props.change.afterContent ?? '') : [])
const cls = { '+': 'plus', '-': 'minus', ' ': '', '⋯': 'gap' }
</script>

<template>
  <details @toggle="open = $event.target.open">
    <summary>
      <span class="badge" :class="change.changeType">{{ change.changeType.toUpperCase() }}</span>
      <span>{{ change.entityName }}</span>
      <span class="kind">{{ change.entityType }}</span>
      <span class="pos">L{{ change.startLine }}–{{ change.endLine }}</span>
    </summary>
    <pre v-if="open"><span v-for="(line, i) in lines" :key="i" :class="cls[line.sign]">{{ line.sign + ' ' + line.text }}</span></pre>
  </details>
</template>
