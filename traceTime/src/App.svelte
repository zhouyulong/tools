<script lang="ts">
  import TaskView from './components/TaskView.svelte'
  import { isTaskPageHash, taskPageTabFromHash } from './lib/routes'
  import SettingsView from './components/SettingsView.svelte'
  import WidgetView from './components/WidgetView.svelte'

  const isTaskPage = isTaskPageHash(location.hash)
  const taskInitialTab = taskPageTabFromHash(location.hash)
  const isSettings = location.hash === '#settings'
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
