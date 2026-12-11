<script setup>
import { t } from './i18n.js'
</script>

<template>
  <article class="help">
    <p>{{ t.helpIntro }}</p>
    <h3>{{ t.helpStart }}</h3>
    <p>{{ t.helpInstall }}</p>
    <ul>
      <li>macOS: <code>brew install sem-cli</code></li>
      <li>Windows: <code>winget install AtaraxyLabs.sem</code></li>
      <li>Linux: <code>github.com/ataraxy-labs/sem</code></li>
    </ul>
    <ol><li v-for="step in t.helpSteps" :key="step">{{ step }}</li></ol>
    <h3>{{ t.helpGood }}</h3>
    <ul><li v-for="note in t.helpNotes" :key="note">{{ note }}</li></ul>
    <h3>Sem Viewer</h3>
    <p>{{ t.helpDownload }} <code>github.com/bitworkers-es/sem-viewer/releases</code></p>
    <p class="muted">{{ t.unofficial }}</p>
  </article>
</template>
