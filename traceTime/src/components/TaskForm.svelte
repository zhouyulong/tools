<script lang="ts">
  import { onMount } from 'svelte'
  import { createTask, openHistory, openSettings } from '../lib/api'
  import { DEFAULT_TASK_PRESETS, loadTaskPresets, taskPresets } from '../lib/taskPresets'

  export let refreshAll: () => Promise<void> = async () => {}

  let name = ''
  let duration = String(DEFAULT_TASK_PRESETS.durationMinutes[0])
  let customMin: number | undefined = DEFAULT_TASK_PRESETS.durationMinutes[0]
  let tag = localStorage.getItem('traceTime:lastTag') ?? '__none__'
  let presets = DEFAULT_TASK_PRESETS
  let unbindPresets: (() => void) | undefined
  let error = ''
  let busy = false

  onMount(() => {
    unbindPresets = taskPresets.subscribe(value => (presets = value))
    void loadTaskPresets().catch(() => {})
    void refreshAll()
    return () => unbindPresets?.()
  })

  $: if (duration !== 'custom' && presets.durationMinutes.length > 0 && !presets.durationMinutes.includes(Number(duration))) {
    duration = String(presets.durationMinutes[0])
    customMin = presets.durationMinutes[0]
  }
  $: if (tag !== '__none__' && presets.tags.length > 0 && !presets.tags.includes(tag)) {
    tag = presets.tags[0]
  }

  async function submit() {
    if (busy) return
    const estMin = duration === 'custom' ? customMin : Number(duration)
    if (estMin === undefined || !Number.isInteger(estMin) || estMin < 1) {
      error = '请输入至少 1 分钟的整数时长'
      return
    }
    busy = true
    error = ''
    try {
      await createTask(name, estMin * 60, tag === '__none__' ? undefined : tag)
      if (tag !== '__none__') localStorage.setItem('traceTime:lastTag', tag)
      await refreshAll()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
</script>

<div class="task-form">
  <div class="form-header">
    <span>开始任务</span>
    <span class="header-actions">
      <button class="ghost" type="button" on:click={openSettings}>设置</button>
      <button class="ghost" type="button" on:click={openHistory}>任务</button>
    </span>
  </div>

  <form class="form" on:submit|preventDefault={submit}>
    <input class="name" placeholder="任务名" bind:value={name} required />
    <div class="row">
      <select aria-label="预估时长" bind:value={duration}>
        {#each presets.durationMinutes as m}
          <option value={String(m)}>{m} 分钟</option>
        {/each}
        <option value="custom">自定义</option>
      </select>
      <select aria-label="标签" bind:value={tag}>
        {#each presets.tags as t}
          <option value={t}>{t}</option>
        {/each}
        <option value="__none__">无标签</option>
      </select>
      <button type="submit" disabled={busy || !name.trim()}>开始</button>
    </div>
    {#if duration === 'custom'}
      <label class="custom-duration">
        自定义分钟
        <input type="number" min="1" step="1" required bind:value={customMin} />
      </label>
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </form>
</div>

<style>
  .task-form { height: auto; min-width: 0; overflow: hidden; padding: 4px 6px; }
  .form-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 4px; color: #aaaeb5; font-size: 11px; }
  .header-actions { display: flex; gap: 3px; }
  .ghost { padding: 1px 5px; border: 1px solid rgba(255, 255, 255, 0.16); border-radius: 4px; color: #d8d8da; background: transparent; cursor: pointer; }
  .ghost:hover { background: rgba(255, 255, 255, 0.08); }
  .form { display: flex; flex-direction: column; gap: 4px; }
  .row { display: flex; gap: 4px; }
  .row > * { flex: 1; min-width: 0; }
  .name { width: 100%; box-sizing: border-box; }
  .custom-duration { display: flex; align-items: center; gap: 4px; font-size: 11px; }
  .custom-duration input { width: 70px; }
  .error { color: #c0392b; font-size: 11px; margin: 0; }
</style>
