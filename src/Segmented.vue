<script setup>
defineProps({ options: { type: Array, required: true }, label: { type: String, required: true } })
const model = defineModel({ type: String, required: true })
</script>

<template>
  <div class="segmented" role="group" :aria-label="label">
    <button v-for="o in options" :key="o.value" :aria-pressed="model === o.value" @click="model = o.value">{{ o.label }}</button>
  </div>
</template>
