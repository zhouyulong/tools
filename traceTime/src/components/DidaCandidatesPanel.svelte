<script lang="ts">
  import {
    ignoreDidaTasks,
    importDidaCandidates,
    listDidaCandidates,
    listDidaIgnoredTasks,
    type DidaCandidate,
    type DidaIgnoredTask,
    type DidaSyncError,
  } from '../lib/api'
  import DidaIgnoredTasks from './DidaIgnoredTasks.svelte'

  export let onChanged: () => Promise<void> | void = async () => {}

  type RangeKind = 'today' | 'tomorrow' | 'custom' | 'unlimited'

  const rangeChoices: { value: RangeKind; label: string }[] = [
    { value: 'today', label: '今天' },
    { value: 'tomorrow', label: '明天' },
    { value: 'custom', label: '自定义' },
    { value: 'unlimited', label: '不限日期' },
  ]

  let range: RangeKind = 'today'
  let customFrom = localDate(new Date())
  let customTo = localDate(new Date())
  let filterText = ''
  let candidates: DidaCandidate[] = []
  let selectedKeys: string[] = []
  let ignored: DidaIgnoredTask[] = []
  let loading = false
  let importing = false
  let ignoring = false
  let error = ''
  let syncError: DidaSyncError | null = null
  let syncResult = ''

  $: selected = candidates.filter(item => selectedKeys.includes(candidateKey(item)))
  $: filtered = candidates.filter(candidate => matchesFilter(candidate, filterText))
  $: allFilteredSelected = filtered.length > 0
    && filtered.every(item => selectedKeys.includes(candidateKey(item)))

  function localDate(value: Date): string {
    const offset = value.getTimezoneOffset() * 60_000
    return new Date(value.getTime() - offset).toISOString().slice(0, 10)
  }

  function candidateKey(candidate: DidaCandidate): string {
    return `${candidate.projectId}:${candidate.taskId}`
  }

  function matchesFilter(candidate: DidaCandidate, raw: string): boolean {
    const query = raw.trim().toLowerCase()
    if (!query) return true
    return [
      candidate.title,
      candidate.note ?? '',
      candidate.projectId,
      candidate.taskId,
      candidate.assignee ?? '',
      candidate.dueDate ?? '',
    ].join('\n').toLowerCase().includes(query)
  }

  function rangeText(kind: RangeKind): string {
    if (kind === 'today') return '今天'
    if (kind === 'tomorrow') return '明天'
    if (kind === 'custom') return `${customFrom} 至 ${customTo}`
    return '不限日期'
  }

  function dateRange(): { dueFrom: string | null; dueTo: string | null } {
    if (range === 'unlimited') return { dueFrom: null, dueTo: null }
    if (range === 'today') {
      const date = localDate(new Date())
      return { dueFrom: date, dueTo: date }
    }
    if (range === 'tomorrow') {
      const date = localDate(new Date(Date.now() + 86_400_000))
      return { dueFrom: date, dueTo: date }
    }
    return { dueFrom: customFrom, dueTo: customTo }
  }

  function messageFrom(error: unknown): string {
    if (error && typeof error === 'object' && 'kind' in error && 'message' in error) {
      const typed = error as DidaSyncError
      return `${didaErrorLabel(typed.kind)}：${typed.message}`
    }
    return String(error)
  }

  function didaErrorLabel(kind: DidaSyncError['kind']): string {
    if (kind === 'cli_missing') return 'DIDA CLI 缺失'
    if (kind === 'not_logged_in') return 'DIDA 未登录'
    if (kind === 'timeout') return 'DIDA 请求超时'
    if (kind === 'parse') return 'DIDA 输出解析失败'
    return 'DIDA 网络失败'
  }

  function toggleAll(event: Event) {
    const checked = (event.currentTarget as HTMLInputElement).checked
    selectedKeys = checked ? filtered.map(candidateKey) : []
  }

  function toggle(candidate: DidaCandidate) {
    const key = candidateKey(candidate)
    selectedKeys = selectedKeys.includes(key)
      ? selectedKeys.filter(item => item !== key)
      : [...selectedKeys, key]
  }

  async function sync() {
    if (loading) return
    loading = true
    error = ''
    syncError = null
    try {
      const result = await listDidaCandidates({ ...dateRange() })
      candidates = result
      selectedKeys = []
      ignored = await listDidaIgnoredTasks()
      syncResult = result.length > 0
        ? `同步完成：${rangeText(range)} 有 ${result.length} 个候选`
        : `同步完成：${rangeText(range)} 范围内暂无候选；可切换“不限日期”查看未安排任务`
    } catch (e) {
      syncResult = ''
      syncError = e && typeof e === 'object' && 'kind' in e ? e as DidaSyncError : null
      error = messageFrom(e)
    } finally {
      loading = false
    }
  }

  async function importSelected() {
    if (importing || selected.length === 0) return
    importing = true
    error = ''
    syncError = null
    try {
      await importDidaCandidates(selected)
      selectedKeys = []
      await sync()
      await onChanged()
    } catch (e) {
      error = messageFrom(e)
    } finally {
      importing = false
    }
  }

  async function ignoreSelected() {
    if (ignoring || selected.length === 0) return
    ignoring = true
    error = ''
    syncError = null
    try {
      ignored = await ignoreDidaTasks(selected)
      await sync()
      await onChanged()
    } catch (e) {
      error = messageFrom(e)
    } finally {
      ignoring = false
    }
  }
</script>

<section class="dida-panel">
  <div class="panel-head">
    <h2>滴答同步</h2>
    <span class="hint">候选不进入队列，导入后才可开始</span>
  </div>
  <div class="controls">
    <select aria-label="日期范围" bind:value={range} on:change={() => (syncResult = '')}>
      {#each rangeChoices as choice}<option value={choice.value}>{choice.label}</option>{/each}
    </select>
    <button type="button" disabled={loading} on:click={sync}>{loading ? '同步中…' : '同步'}</button>
  </div>
  {#if range === 'custom'}
    <div class="controls date-controls">
      <input aria-label="开始日期" type="date" bind:value={customFrom} on:change={() => (syncResult = '')} />
      <input aria-label="结束日期" type="date" bind:value={customTo} on:change={() => (syncResult = '')} />
    </div>
  {/if}
  <input class="filter" type="search" placeholder="按标题、备注、项目或负责人过滤" bind:value={filterText} />
  {#if !loading && syncResult}
    <p class="sync-status">{syncResult}</p>
  {/if}
  {#if syncError}
    <p class="error">
      <strong>{didaErrorLabel(syncError.kind)}</strong>
      <span>{syncError.message}</span>
    </p>
    {#if syncError.kind === 'cli_missing'}
      <div class="install-help">
        <span>未检测到 DIDA CLI。请先安装并登录：</span>
        <pre>npm install -g @suibiji/dida-cli
dida auth login</pre>
        <a href="https://help.dida365.com/articles/7464976698707017728" target="_blank" rel="noreferrer">打开安装/使用帮助</a>
      </div>
    {/if}
  {:else if error}
    <p class="error">{error}</p>
  {/if}

  {#if loading}
    <p class="empty">正在读取滴答候选…</p>
  {:else}
    {#if selected.length > 0}
      <div class="batch">
        <button type="button" disabled={importing} on:click={importSelected}>
          {importing ? '导入中…' : `导入所选（${selected.length}）`}
        </button>
        <button type="button" disabled={ignoring} on:click={ignoreSelected}>
          {ignoring ? '忽略中…' : `忽略所选（${selected.length}）`}
        </button>
      </div>
    {/if}
    {#if filtered.length === 0}
      <p class="empty">{candidates.length === 0 ? '当前结果为空' : '过滤后无候选'}</p>
    {:else}
      <ul>
        {#each filtered as candidate (candidateKey(candidate))}
          <li>
            <label class="row">
              <input
                type="checkbox"
                checked={selectedKeys.includes(candidateKey(candidate))}
                on:change={() => toggle(candidate)}
              />
              <span class="title-line">
                <strong>{candidate.title}</strong>
                <span class="owner" class:unknown={!candidate.ownerKnown}>
                  {candidate.ownerKnown ? (candidate.assignee ?? '负责人未知') : '负责人未知'}
                </span>
              </span>
              <span class="meta">
                {#if candidate.dueDate}<span>截止 {candidate.dueDate}</span>{/if}
                <span title={`${candidate.projectId} / ${candidate.taskId}`}>项目 {candidate.projectId}</span>
              </span>
            </label>
            {#if candidate.note}<p class="note">{candidate.note}</p>{/if}
          </li>
        {/each}
      </ul>
      <div class="list-foot">
        <label><input type="checkbox" checked={allFilteredSelected} on:change={toggleAll} />全选过滤结果</label>
        <span>共 {filtered.length} 项</span>
      </div>
    {/if}
  {/if}
  <DidaIgnoredTasks compact />
</section>

<style>
  .dida-panel { margin-top: 12px; padding: 10px; border: 1px solid rgba(255,255,255,0.1); border-radius: 7px; background: #242429; }
  .panel-head { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; }
  h2 { margin: 0; font-size: 14px; }
  .hint { color: #9ca0a8; font-size: 10px; }
  .controls { display: flex; align-items: center; gap: 6px; margin-top: 8px; }
  .controls select { flex: 0 0 128px; min-width: 0; }
  .controls button { flex: none; cursor: pointer; }
  .sync-status { margin: 8px 0 0; color: #7bd88f; font-size: 10px; font-weight: 650; }
  .date-controls { grid-template-columns: 1fr 1fr; display: grid; }
  .filter { width: 100%; margin-top: 8px; }
  .install-help { margin: 8px 0 0; padding: 7px; border: 1px solid rgba(255,177,119,0.35); border-radius: 6px; color: #f3c272; background: rgba(243,194,114,0.08); font-size: 10px; }
  .install-help span, .install-help pre { display: block; }
  .install-help pre { margin: 5px 0; padding: 6px; overflow-x: auto; color: #e8e8ea; background: #191a1e; border-radius: 4px; white-space: pre; }
  .install-help a { color: #8ab4ff; }
  .batch { display: flex; gap: 6px; margin-top: 8px; }
  .batch button { cursor: pointer; }
  ul { margin: 8px 0 0; padding: 0; list-style: none; }
  li { padding: 6px 0; border-bottom: 1px solid rgba(255,255,255,0.07); }
  .row { display: flex; align-items: center; gap: 7px; cursor: pointer; }
  .row input { flex: none; }
  .title-line { flex: 1; min-width: 0; display: flex; align-items: center; gap: 5px; }
  .title-line strong { min-width: 0; overflow: hidden; font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
  .owner { flex: none; max-width: 76px; overflow: hidden; padding: 1px 4px; border-radius: 999px; color: #a5d7ba; background: rgba(57,169,107,0.16); font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }
  .owner.unknown { color: #f3c272; background: rgba(241,196,15,0.14); }
  .meta { flex: none; display: flex; align-items: center; gap: 5px; color: #9ca0a8; font-size: 9px; }
  .note { margin: 3px 0 0 21px; color: #b8bcc2; font-size: 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .list-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-top: 7px; color: #9ca0a8; font-size: 10px; }
  .list-foot label { display: inline-flex; align-items: center; gap: 3px; cursor: pointer; }
  .empty { margin: 8px 0 0; color: #90959d; font-size: 11px; }
  .error { margin: 8px 0 0; padding: 6px; border-radius: 5px; color: #ffb2ab; background: rgba(207,87,77,0.15); font-size: 10px; }
  .error strong { display: block; margin-bottom: 2px; }
  .error span { display: block; word-break: break-word; }
</style>
