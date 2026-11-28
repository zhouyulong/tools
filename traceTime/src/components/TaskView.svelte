<script lang="ts">
  import PendingTasksView from './PendingTasksView.svelte'
  import HistoryView from './HistoryView.svelte'
  import { taskPageTabFromHash, type TaskPageTab } from '../lib/routes'

  export let initialTab: TaskPageTab = taskPageTabFromHash(location.hash)

  let activeTab: TaskPageTab = initialTab
  const tabs: { value: TaskPageTab; label: string }[] = [
    { value: 'pending', label: '待完成任务' },
    { value: 'history', label: '历史任务' },
  ]
</script>

<div class="task-page">
  <header>
    <div class="tabs" role="tablist" aria-label="任务页">
      {#each tabs as tab (tab.value)}
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === tab.value}
          class:on={activeTab === tab.value}
          on:click={() => (activeTab = tab.value)}
        >
          {tab.label}
        </button>
      {/each}
    </div>
  </header>
  <main>
    {#if activeTab === 'pending'}
      <PendingTasksView />
    {:else}
      <HistoryView />
    {/if}
  </main>
</div>

<style>
  .task-page { display: flex; flex-direction: column; width: 100%; height: 100%; min-height: 0; overflow: hidden; background: #1e1e22; }
  header { flex: none; padding: 8px 12px 0; border-bottom: 1px solid rgba(255,255,255,0.1); background: #242429; }
  .tabs { display: flex; gap: 4px; }
  .tabs button { min-width: 84px; height: 26px; border: 0; border-radius: 6px 6px 0 0; color: #aeb2b8; background: transparent; cursor: pointer; font-size: 11px; }
  .tabs button.on { color: #fff; font-weight: 650; background: #1e1e22; }
  main { flex: 1; min-height: 0; overflow: auto; }
</style>
