import { computed, ref, watchEffect } from 'vue'

const messages = {
  en: {
    changes: 'Changes', help: 'Help', tabs: 'View', language: 'Language', theme: 'Theme', range: 'Range',
    system: 'System', light: 'Light', dark: 'Dark',
    uncommitted: 'Uncommitted', lastCommit: 'Last commit', last5: 'Last 5', sinceMain: 'Since main',
    filter: 'Filter by file or name', docs: 'docs (.md)', entities: 'entities', error: 'error',
    openRepo: 'Open repository', none: 'None selected', recent: 'Recent', other: 'Open another folder…',
    forget: 'Remove from recent', chooseTitle: 'Choose a git repository',
    pickFirst: 'Open a repository to see its changes.',
    empty: 'Nothing to show. New files without "git add" are not listed.',
    noSem: 'Could not run sem. Is it installed? See the Help tab.',
    badRef: 'Invalid git reference.',
    by: 'Developed by BitWorkers',
    helpIntro: 'Sem Viewer shows which functions, classes and methods changed in a git repository, instead of loose lines. It refreshes every 3 seconds.',
    helpStart: 'Getting started',
    helpInstall: 'Install sem (once):',
    helpSteps: ['Open a repository with the button at the top left.', 'Pick what to compare: uncommitted work or recent commits.', 'Click an entity to see what changed inside it.'],
    helpGood: 'Good to know', helpDownload: 'Download and updates of Sem Viewer:',
    helpNotes: ['New files appear once you run "git add".', 'Sem Viewer only reads: it never modifies your repository.', 'It sends nothing anywhere; it just runs sem on your machine. If you enabled sem cloud, sem itself may upload data.'],
    unofficial: 'Unofficial viewer, not affiliated with the authors of sem.',
  },
  es: {
    changes: 'Cambios', help: 'Ayuda', tabs: 'Vista', language: 'Idioma', theme: 'Tema', range: 'Rango',
    system: 'Sistema', light: 'Claro', dark: 'Oscuro',
    uncommitted: 'Sin commitear', lastCommit: 'Último commit', last5: 'Últimos 5', sinceMain: 'Desde main',
    filter: 'Filtrar por fichero o nombre', docs: 'docs (.md)', entities: 'entidades', error: 'error',
    openRepo: 'Abrir repositorio', none: 'Ninguno seleccionado', recent: 'Recientes', other: 'Abrir otra carpeta…',
    forget: 'Quitar de recientes', chooseTitle: 'Elige un repositorio git',
    pickFirst: 'Abre un repositorio para ver sus cambios.',
    empty: 'No hay cambios que mostrar. Los ficheros nuevos sin "git add" no salen.',
    noSem: 'No se pudo ejecutar sem. ¿Está instalado? Mira la pestaña Ayuda.',
    badRef: 'Referencia de git no válida.',
    by: 'Desarrollado por BitWorkers',
    helpIntro: 'Sem Viewer muestra qué funciones, clases y métodos han cambiado en un repositorio git, en lugar de líneas sueltas. Se actualiza cada 3 segundos.',
    helpStart: 'Primeros pasos',
    helpInstall: 'Instala sem (una vez):',
    helpSteps: ['Abre un repositorio con el botón de arriba a la izquierda.', 'Elige qué comparar: trabajo sin commitear o commits recientes.', 'Pulsa una entidad para ver qué ha cambiado dentro.'],
    helpGood: 'Conviene saber', helpDownload: 'Descarga y actualizaciones de Sem Viewer:',
    helpNotes: ['Los ficheros nuevos aparecen al hacer "git add".', 'Sem Viewer solo lee: nunca modifica tu repositorio.', 'No envía nada a ningún sitio; solo ejecuta sem en tu equipo. Si activaste sem cloud, el propio sem puede subir datos.'],
    unofficial: 'Visor no oficial, sin relación con los autores de sem.',
  },
}

export const lang = ref(localStorage.getItem('lang') ?? (navigator.language.startsWith('es') ? 'es' : 'en'))
export const t = computed(() => messages[lang.value] ?? messages.en)

watchEffect(() => { document.documentElement.lang = lang.value })
export function setLang(value) {
  lang.value = value
  localStorage.setItem('lang', value)
}
