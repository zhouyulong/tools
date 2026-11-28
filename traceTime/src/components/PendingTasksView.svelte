<script lang="ts">
  import { onMount } from 'svelte'
  import {
    createPendingTask,
    deletePendingTask,
    listPendingTasks,
    startPendingTask,
    updatePendingTask,
    type PendingTask,
    type PendingTaskInput,
  } from '../lib/api'
  import DidaCandidatesPanel from './DidaCandidatesPanel.svelte'
  import { fmtHMS } from '../lib/format'

  let tasks: PendingTask[] = []
  let loading = true
  let startingId: string | null = null
  let deletingId: string | null = null
  let confirmDeleteId: string | null = null
  let editingId: string | null = null
  let error = ''
  let formError = ''
  let editError = ''
  let busy = false
  let sourceFilter: 'all' | 'manual' | 'dida' = 'all'
  let filterText = ''

  let title = ''
  let note = ''
  let estimatedMinutes: number | undefined
  let tag = ''
  let targetDate = ''

  let editTitle = ''
  let editNote = ''
  let editEstimatedMinutes: number | undefined
  let editTag = ''
  let editTargetDate = ''

  $: filtered = tasks.filter(task => matchesFilter(task, sourceFilter, filterText))

  function matchesFilter(task: PendingTask, source: 'all' | 'manual' | 'dida', raw: string): boolean {
    if (source !== 'all' && task.source !== source) return false
    const query = raw.trim().toLowerCase()
    if (!query) return true
    return [
      task.title,
      task.note ?? '',
      task.tag ?? '',
      task.targetDate ?? '',
    ].join('\n').toLowerCase().includes(query)
  }

  function secondsFromMinutes(minutes: number | undefined): number | null {
    if (minutes === undefined || Number.isNaN(minutes)) return null
    return Math.round(minutes * 60)
  }

  function inputFrom(titleValue: string, noteValue: string, minutes: number | undefined,
                     tagValue: string, dateValue: string): PendingTaskInput {
    return {
      title: titleValue.trim(),
      note: noteValue.trim() || null,
      estSeconds: secondsFromMinutes(minutes),
      tag: tagValue.trim() || null,
      targetDate: dateValue || null,
    }
  }

  function startEdit(task: PendingTask) {
    if (busy || startingId || deletingId) return
    editingId = task.id
    editTitle = task.title
    editNote = task.note ?? ''
    editEstimatedMinutes = task.estSeconds === null ? undefined : task.estSeconds / 60
    editTag = task.tag ?? ''
    editTargetDate = task.targetDate ?? ''
    editError = ''
    formError = ''
  }

  function cancelEdit() {
    editingId = null
    editError = ''
  }

  async function load() {
    error = ''
    try {
      tasks = await listPendingTasks()
    } catch (e) {
      error = String(e)
    } finally {
      loading = false
    }
  }

  async function add() {
    if (busy) return
    if (!title.trim()) {
      formError = '请输入任务标题'
      return
    }
    if (estimatedMinutes !== undefined && (!Number.isFinite(estimatedMinutes) || estimatedMinutes <= 0)) {
      formError = '预计时长必须大于 0 分钟'
      return
    }
    busy = true
    formError = ''
    error = ''
    try {
      const input = inputFrom(title, note, estimatedMinutes, tag, targetDate)
      await createPendingTask(input)
      title = ''
      note = ''
      estimatedMinutes = undefined
      tag = ''
      targetDate = ''
      await load()
    } catch (e) {
      formError = String(e)
    } finally {
      busy = false
    }
  }

  async function saveEdit(task: PendingTask) {
    if (busy) return
    if (!editTitle.trim()) {
      editError = '请输入任务标题'
      return
    }
    if (editEstimatedMinutes !== undefined && (!Number.isFinite(editEstimatedMinutes) || editEstimatedMinutes <= 0)) {
      editError = '预计时长必须大于 0 分钟'
      return
    }
    busy = true
    editError = ''
    error = ''
    try {
      const input: PendingTaskInput = {
        ...inputFrom(editTitle, editNote, editEstimatedMinutes, editTag, editTargetDate),
        source: task.source,
        didaProjectId: task.didaProjectId,
        didaTaskId: task.didaTaskId,
      }
      await updatePendingTask(task.id, input)
      editingId = null
      await load()
    } catch (e) {
      editError = String(e)
    } finally {
      busy = false
    }
  }

  async function remove(task: PendingTask) {
    if (deletingId) return
    const key = task.id
    if (confirmDeleteId !== key) {
      confirmDeleteId = key
      return
    }
    deletingId = key
    confirmDeleteId = null
    error = ''
    try {
      await deletePendingTask(key)
      tasks = tasks.filter(item => item.id !== key)
    } catch (e) {
      error = String(e)
      await load()
    } finally {
      deletingId = null
    }
  }

  async function start(task: PendingTask) {
    if (startingId || busy) return
    startingId = task.id
    error = ''
    try {
      await startPendingTask(task.id)
      tasks = tasks.filter(item => item.id !== task.id)
    } catch (e) {
      error = String(e)
      // The backend uses a transaction, but refresh keeps the visible queue truthfully in sync.
      await load()
    } finally {
      startingId = null
    }
  }

  onMount(() => {
    const onFocus = () => { void load() }
    window.addEventListener('focus', onFocus)
    void load()
    return () => window.removeEventListener('focus', onFocus)
  })
</script>

<div class="pending">
  <section class="manual-panel">
    <h2>手动添加</h2>
    <form class="add-form" on:submit|preventDefault={add}>
      <input aria-label="任务标题" placeholder="任务标题（必填）" bind:value={title} required />
      <input aria-label="备注" placeholder="备注（可选）" bind:value={note} />
      <div class="row">
        <input aria-label="预计分钟" type="number" min="0.5" step="0.5" placeholder="预计分钟（可选）" bind:value={estimatedMinutes} />
        <input aria-label="标签" placeholder="标签（可选）" bind:value={tag} />
        <input aria-label="目标日期" type="date" bind:value={targetDate} />
        <button type="submit" disabled={busy || !title.trim()}>添加</button>
      </div>
      {#if formError}<p class="error">{formError}</p>{/if}
    </form>
  </section>

  <section class="queue-panel">
    <div class="panel-head">
      <h2>待完成任务</h2>
      <span class="count">{tasks.length} 项 · 不自动开始</span>
    </div>
    <div class="filters">
      <select aria-label="来源筛选" bind:value={sourceFilter}>
        <option value="all">全部来源</option>
        <option value="manual">手动</option>
        <option value="dida">滴答</option>
      </select>
      <input type="search" placeholder="过滤队列" bind:value={filterText} />
    </div>
    {#if error}<p class="error">{error}</p>{/if}
    {#if loading}
      <p class="empty">正在加载队列…</p>
    {:else if filtered.length === 0}
      <p class="empty">{tasks.length === 0 ? '暂无待完成任务' : '过滤后无任务'}</p>
    {:else}
      <ul>
        {#each filtered as task (task.id)}
          <li>
            {#if editingId === task.id}
              <div class="editor">
                <input aria-label="编辑任务标题" bind:value={editTitle} />
                <input aria-label="编辑备注" placeholder="备注" bind:value={editNote} />
                <div class="row">
                  <input aria-label="编辑预计分钟" type="number" min="0.5" step="0.5" bind:value={editEstimatedMinutes} />
                  <input aria-label="编辑标签" placeholder="标签" bind:value={editTag} />
                  <input aria-label="编辑目标日期" type="date" bind:value={editTargetDate} />
                </div>
                {#if editError}<p class="error">{editError}</p>{/if}
                <div class="row actions">
                  <button disabled={busy} on:click={() => saveEdit(task)}>{busy ? '保存中…' : '保存'}</button>
                  <button disabled={busy} class="secondary" on:click={cancelEdit}>取消</button>
                </div>
              </div>
            {:else}
              <div class="item-head">
                <strong title={task.title}>{task.title}</strong>
                <span class="badge" class:dida={task.source === 'dida'}>
                  {task.source === 'dida' ? '滴答' : '手动'}
                </span>
                {#if task.source === 'dida' && !task.didaProjectId}<span class="badge unknown">来源不完整</span>{/if}
              </div>
              <div class="item-meta">
                {#if task.estSeconds !== null}<span>预计 {fmtHMS(task.estSeconds)}</span>{/if}
                {#if task.tag}<span>{task.tag}</span>{/if}
                {#if task.targetDate}<span>目标 {task.targetDate}</span>{/if}
                <span class="ids" title={`${task.didaProjectId ?? ''} / ${task.didaTaskId ?? ''}`}>{task.source === 'dida' ? `${task.didaProjectId} / ${task.didaTaskId}` : ''}</span>
              </div>
              {#if task.note}<p class="note" title={task.note}>{task.note}</p>{/if}
              <div class="row actions">
                <button disabled={startingId !== null || deletingId !== null || busy || editingId !== null} on:click={() => start(task)}>
                  {startingId === task.id ? '开始中…' : '开始'}
                </button>
                <button disabled={startingId !== null || deletingId !== null || busy || editingId !== null} class="secondary" on:click={() => startEdit(task)}>编辑</button>
                {#if confirmDeleteId === task.id}
                  <button disabled={deletingId !== null} on:click={() => remove(task)}>{deletingId === task.id ? '删除中…' : '确认删除'}</button>
                  <button disabled={deletingId !== null} class="secondary" on:click={() => (confirmDeleteId = null)}>取消</button>
                {:else}
                  <button disabled={startingId !== null || deletingId !== null || busy || editingId !== null} class="secondary" on:click={() => remove(task)}>删除</button>
                {/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <DidaCandidatesPanel onChanged={load} />
</div>

<style>
  .pending { max-width: 100%; color: #f0f0f0; }
  h2 { margin: 0; font-size: 14px; }
  section { padding: 10px; margin-bottom: 10px; border: 1px solid rgba(255,255,255,0.1); border-radius: 7px; background: #242429; }
  .add-form { display: grid; gap: 6px; margin-top: 8px; }
  .row { display: flex; align-items: center; gap: 6px; }
  .row > input, .row > button { min-width: 0; }
  .add-form .row > input { flex: 1; }
  .add-form .row > button { flex: none; cursor: pointer; }
  .panel-head { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; }
  .count { color: #9ca0a8; font-size: 10px; }
  .filters { display: flex; gap: 6px; margin-top: 8px; }
  .filters select { flex: 0 0 108px; }
  .filters input { flex: 1; min-width: 0; }
  ul { margin: 9px 0 0; padding: 0; list-style: none; }
  li { padding: 8px 0; border-bottom: 1px solid rgba(255,255,255,0.07); }
  li:last-child { border-bottom: 0; }
  .item-head { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .item-head strong { min-width: 0; overflow: hidden; font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
  .badge { flex: none; padding: 2px 5px; border-radius: 999px; color: #b8bcc2; background: rgba(255,255,255,0.1); font-size: 9px; }
  .badge.dida { color: #a5d7ba; background: rgba(57,169,107,0.18); }
  .badge.unknown { color: #f3c272; background: rgba(241,196,15,0.16); }
  .item-meta { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 4px; color: #9ca0a8; font-size: 10px; }
  .ids { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .note { margin: 4px 0 0; color: #b8bcc2; font-size: 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actions { margin-top: 7px; }
  .actions button { min-width: 52px; height: 22px; cursor: pointer; }
  .actions button.secondary { opacity: 0.85; }
  .editor { display: grid; gap: 6px; }
  .editor .row > input { flex: 1; }
  .error { margin: 6px 0 0; padding: 6px; border-radius: 5px; color: #ffb2ab; background: rgba(207,87,77,0.15); font-size: 10px; }
  .empty { margin: 9px 0 0; color: #90959d; font-size: 11px; }
</style>
