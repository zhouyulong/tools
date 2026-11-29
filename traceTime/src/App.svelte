<script lang="ts">
  import { onMount } from 'svelte'
  import { listen } from '@tauri-apps/api/event'
  import TaskView from './components/TaskView.svelte'
  import { getSetting } from './lib/api'
  import { isTaskPageHash, taskPageTabFromHash } from './lib/routes'
  import SettingsView from './components/SettingsView.svelte'
  import WidgetView from './components/WidgetView.svelte'
  import { applyUiFontScale } from './lib/uiScale'

  const isTaskPage = isTaskPageHash(location.hash)
  const taskInitialTab = taskPageTabFromHash(location.hash)
  const isSettings = location.hash === '#settings'
  let stopUiScaleListener: (() => void) | undefined

  onMount(() => {
    void getSetting('ui_font_scale')
      .then(applyUiFontScale)
      .catch(() => {})
    void listen<number>('ui-font-scale-changed', event => {
      applyUiFontScale(event.payload)
    }).then(unlisten => { stopUiScaleListener = unlisten })
    return () => { stopUiScaleListener?.() }
  })
</script>

<div class="app-shell">
  {#if isTaskPage}
    <TaskView initialTab={taskInitialTab} />
  {:else if isSettings}
    <SettingsView />
  {:else}
    <WidgetView />
  {/if}
</div>

<style>
  .app-shell { width: 100%; height: 100%; overflow: hidden; }
</style>
