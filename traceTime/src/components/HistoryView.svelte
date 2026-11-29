<script lang="ts">
  import { onMount } from 'svelte'
  import { getSetting, listFinished, setSetting, taskDetail, deleteTask, deleteTasks, retryDidaSync, type Task, type TaskDetail, type DidaSyncError } from '../lib/api'
  import { exportTaskDetail, exportTaskDetails } from '../lib/taskExport'
  import { historyDayLabel, historyTimeline, selectTaskIdsByDateRange, taskLocalDay, wallClockSeconds, segmentSeconds, durationPercent } from '../lib/history'
  import { fmtHMS } from '../lib/format'
  import {
    DEFAULT_HISTORY_SIDEBAR_WIDTH,
    HISTORY_SIDEBAR_WIDTH_KEY,
    HISTORY_SIDEBAR_WIDTH_MAX,
    HISTORY_SIDEBAR_WIDTH_MIN,
    normalizeHistorySidebarWidth,
  } from '../lib/settings'
  import TimelineBar from './TimelineBar.svelte'

  let tasks: Task[] = []
  let selected: TaskDetail | null = null
  let groups: { day: string; items: Task[] }[] = []
  let loading = true
  let detailLoading = false
  let error = ''
  let selectSeq = 0
  let listSeq = 0
  let selectedId: string | null = null
  let confirmDeleteId: string | null = null
  let deleting = false
  let selectedIds: string[] = []
  let confirmBatchDelete = false
  let exporting = false
  let exportFrom = ''
  let exportTo = ''
  let dateRangeActive = false
  let confirmedFrom = ''
  let confirmedTo = ''
  let pageRoot: HTMLElement
  let sidebarWidth = DEFAULT_HISTORY_SIDEBAR_WIDTH
  let resizingSidebar = false
  let retryingDida = false
  const deletedIds = new Set<string>()

  $: timeline = historyTimeline(selected)
  $: wallSeconds = selected ? wallClockSeconds(selected.task, timeline.segments) : 0
  $: visibleTasks = dateRangeActive ? tasks.filter(inConfirmedRange) : tasks
  $: allSelected = visibleTasks.length > 0 && selectedIds.length === visibleTasks.length
  $: rangeTasks = exportFrom && exportTo && exportFrom <= exportTo ? tasks.filter(inExportRange) : []
  $: rangeTaskCount = rangeTasks.length
  $: rangeDayCount = new Set(rangeTasks.map(task => taskLocalDay(task.finished_at))).size
  $: confirmedDayCount = new Set(visibleTasks.map(task => taskLocalDay(task.finished_at))).size

  function dayOf(task: Task): string {
    return taskLocalDay(task.finished_at)
  }

  function regroup() {
    const map = new Map<string, Task[]>()
    for (const task of visibleTasks) {
      const day = dayOf(task)
      if (!map.has(day)) map.set(day, [])
      map.get(day)!.push(task)
    }
    groups = [...map.entries()].map(([day, items]) => ({ day, items }))
  }

  function deviation(task: Task): number {
    return task.net_seconds - task.est_seconds
  }

  function deviationText(task: Task): string {
    const delta = deviation(task)
    if (delta > 0) return `超 ${fmtHMS(delta)}`
    if (delta < 0) return `少 ${fmtHMS(-delta)}`
    return '准时'
  }

  function didaStatusText(task: Task): string {
    if (task.dida_sync_status === 'success') return '已回写'
    if (task.dida_sync_status === 'pending') return '回写中'
    if (task.dida_sync_status === 'failed') return '回写失败'
    return '滴答任务'
  }

  function didaStatusClass(task: Task): string {
    return task.dida_sync_status ?? 'linked'
  }

  function hasDidaLink(task: Task): boolean {
    return task.dida_project_id !== null && task.dida_task_id !== null
  }

  function canRetryDida(task: Task): boolean {
    return hasDidaLink(task) && task.dida_sync_status !== 'success'
  }

  function didaErrorLabel(error: DidaSyncError): string {
    if (error.kind === 'cli_missing') return 'DIDA CLI 缺失'
    if (error.kind === 'not_logged_in') return 'DIDA 未登录'
    if (error.kind === 'timeout') return 'DIDA 请求超时'
    if (error.kind === 'parse') return 'DIDA 输出解析失败'
    return 'DIDA 网络失败'
  }

  function localTime(value: string): string {
    return new Date(value).toLocaleString('zh-CN', {
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hour12: false,
    })
  }

  function inExportRange(task: Task): boolean {
    const day = taskLocalDay(task.finished_at)
    if (!day) return false
    if (exportFrom && day < exportFrom) return false
    if (exportTo && day > exportTo) return false
    return true
  }

  function inConfirmedRange(task: Task): boolean {
    const day = taskLocalDay(task.finished_at)
    if (!day) return false
    if (confirmedFrom && day < confirmedFrom) return false
    if (confirmedTo && day > confirmedTo) return false
    return true
  }

  function kindLabel(kind: string): string {
    if (kind === 'work') return '工作'
    if (kind === 'pause') return '暂停'
    return kind
  }

  function toggleAll(event: Event) {
    const checked = (event.currentTarget as HTMLInputElement).checked
    selectedIds = checked ? visibleTasks.map(task => task.id) : []
    confirmBatchDelete = false
  }

  function selectByDates() {
    if (exporting || deleting) return
    const ids = selectTaskIdsByDateRange(tasks, exportFrom, exportTo)
    confirmBatchDelete = false
    if (ids.length === 0) {
      error = '所选日期范围内没有历史任务'
      return
    }
    error = ''
    dateRangeActive = true
    confirmedFrom = exportFrom
    confirmedTo = exportTo
    selectedIds = ids
    regroup()
  }

  function clearDateRange() {
    dateRangeActive = false
    confirmedFrom = ''
    confirmedTo = ''
    selectedIds = []
    confirmBatchDelete = false
    regroup()
  }

  function moveSidebarResize(event: PointerEvent) {
    if (!resizingSidebar) return
    const left = pageRoot.getBoundingClientRect().left
    sidebarWidth = Math.min(
      HISTORY_SIDEBAR_WIDTH_MAX,
      Math.max(HISTORY_SIDEBAR_WIDTH_MIN, Math.round(event.clientX - left)),
    )
  }

  function stopSidebarResize(event: PointerEvent) {
    if (!resizingSidebar) return
    resizingSidebar = false
    window.removeEventListener('pointermove', moveSidebarResize)
    void setSetting(HISTORY_SIDEBAR_WIDTH_KEY, String(sidebarWidth)).catch(() => {
      // Width remains effective for this session if persistence is unavailable.
    })
    event.preventDefault()
  }

  function startSidebarResize(event: PointerEvent) {
    if (event.button !== 0) return
    event.preventDefault()
    resizingSidebar = true
    window.addEventListener('pointermove', moveSidebarResize)
    window.addEventListener('pointerup', stopSidebarResize, { once: true })
  }

  async function select(task: Task) {
    if (deleting) return
    confirmDeleteId = null
    confirmBatchDelete = false
    selected = null
    selectedId = task.id
    selectedIds = selectedIds.filter(id => id !== task.id)
    const seq = ++selectSeq
    detailLoading = true
    error = ''
    try {
      const detail = await taskDetail(task.id)
      if (seq !== selectSeq) return
      selected = detail
    } catch (e) {
      if (seq !== selectSeq) return
      error = String(e)
    } finally {
      if (seq === selectSeq) detailLoading = false
    }
  }

  async function reload() {
    const seq = ++listSeq
    error = ''
    try {
      const result = await listFinished()
      if (seq !== listSeq) return
      tasks = result.filter(task => !deletedIds.has(task.id))
      selectedIds = selectedIds.filter(id => tasks.some(task => task.id === id))
      if (selectedIds.length === 0) confirmBatchDelete = false
      regroup()
      if (selectedId && !tasks.some(task => task.id === selectedId)) {
        selectedId = null
        selected = null
        confirmDeleteId = null
        selectedIds = selectedIds.filter(id => id !== selectedId)
        ++selectSeq // Invalidate an outstanding detail request as well.
        detailLoading = false
      }
    } catch (e) {
      if (seq === listSeq) error = String(e)
    } finally {
      if (seq === listSeq) loading = false
    }
  }

  async function removeSelected() {
    if (!selected || deleting || detailLoading) return
    const id = selected.task.id
    if (confirmDeleteId !== id) {
      confirmDeleteId = id
      return
    }
    deleting = true
    error = ''
    try {
      await deleteTask(id)
      deletedIds.add(id) // A focus refresh already in flight cannot resurrect this row.
      tasks = tasks.filter(task => task.id !== id)
      regroup()
      ++selectSeq
      selectedId = null
      selected = null
      detailLoading = false
      confirmDeleteId = null
    } catch (e) {
      error = String(e)
    } finally {
      deleting = false
    }
  }

  async function removeMany() {
    if (deleting || selectedIds.length === 0) return
    if (!confirmBatchDelete) {
      confirmBatchDelete = true
      return
    }
    deleting = true
    error = ''
    const ids = [...selectedIds]
    try {
      await deleteTasks(ids)
      for (const id of ids) deletedIds.add(id)
      selectedIds = []
      confirmBatchDelete = false
      tasks = tasks.filter(task => !ids.includes(task.id))
      regroup()
      if (selectedId && ids.includes(selectedId)) {
        ++selectSeq
        selectedId = null
        selected = null
        detailLoading = false
        confirmDeleteId = null
      }
    } catch (e) {
      error = String(e)
    } finally {
      deleting = false
    }
  }

  async function retryDida(task: Task) {
    if (retryingDida) return
    retryingDida = true
    error = ''
    try {
      await retryDidaSync(task.id)
      await Promise.all([reload(), task.id === selectedId ? select(task) : Promise.resolve()])
    } catch (e) {
      error = e && typeof e === 'object' && 'kind' in e
        ? `${didaErrorLabel(e as DidaSyncError)}：${String((e as { message?: unknown }).message)}`
        : String(e)
      if (task.id === selectedId) await select(task)
    } finally {
      retryingDida = false
    }
  }

  async function exportMany() {
    if (deleting || exporting || selectedIds.length === 0) return
    const ids = [...selectedIds]
    exporting = true
    error = ''
    try {
      const details = await Promise.all(ids.map(id => taskDetail(id)))
      const saved = await exportTaskDetails(details)
      if (!saved) error = '已取消导出'
    } catch (e) {
      error = String(e)
    } finally {
      exporting = false
    }
  }

  async function exportSelected() {
    if (!selected || exporting || detailLoading) return
    exporting = true
    error = ''
    try {
      const saved = await exportTaskDetail(selected)
      if (!saved) error = '已取消导出'
    } catch (e) {
      error = String(e)
    } finally {
      exporting = false
    }
  }

  onMount(() => {
    const onFocus = () => { void reload() }
    window.addEventListener('focus', onFocus)
    void reload()
    void getSetting(HISTORY_SIDEBAR_WIDTH_KEY)
      .then(value => { sidebarWidth = normalizeHistorySidebarWidth(value) })
      .catch(() => {})
    return () => {
      window.removeEventListener('focus', onFocus)
      window.removeEventListener('pointermove', moveSidebarResize)
      resizingSidebar = false
      ++listSeq
      ++selectSeq
    }
  })
</script>

<div
  class="history"
  bind:this={pageRoot}
  style={`grid-template-columns: ${sidebarWidth}px 6px minmax(0, 1fr)`}
>
  <aside>
    <div class="list-header">
      <h2>历史任务</h2>
      <label class="batch-select"><input type="checkbox" checked={allSelected} disabled={deleting || tasks.length === 0} on:change={toggleAll} />全选</label>
    </div>
    <div class="export-range">
      <label>
        <span>开始日期</span>
        <input aria-label="导出开始日期" type="date" bind:value={exportFrom} />
      </label>
      <label>
        <span>结束日期</span>
        <input aria-label="导出结束日期" type="date" bind:value={exportTo} />
      </label>
      <button
        type="button"
        disabled={exporting || deleting || !exportFrom || !exportTo || exportFrom > exportTo}
        on:click={selectByDates}
      >
        确定选择
      </button>
      {#if dateRangeActive}
        <button type="button" disabled={deleting} on:click={clearDateRange}>取消范围</button>
      {/if}
    </div>
    {#if exportFrom && exportTo && exportFrom <= exportTo}
      {#if dateRangeActive && rangeTaskCount > 0}
        <p class="selection-preview confirmed">
          已确定选择 {confirmedFrom} 至 {confirmedTo} · {confirmedDayCount} 天；已勾选 {selectedIds.length}/{visibleTasks.length} 个任务。
        </p>
      {:else}
        <p class="selection-preview">
          {rangeTaskCount > 0
            ? `范围内有 ${rangeTaskCount} 个任务 · ${rangeDayCount} 天`
            : '范围内暂无历史任务'}
        </p>
      {/if}
    {/if}
    {#if exportFrom && exportTo && exportFrom > exportTo}
      <p class="range-error">开始日期不能晚于结束日期</p>
    {/if}
    {#if selectedIds.length > 0}
      <div class="batch-actions">
        <button disabled={deleting || exporting} on:click={exportMany}>
          {exporting ? '正在导出…' : `导出所选（${selectedIds.length}）`}
        </button>
        <button disabled={deleting || exporting} on:click={removeMany}>
          {deleting ? '正在删除…' : confirmBatchDelete ? `确认删除所选（${selectedIds.length}）` : `删除所选（${selectedIds.length}）`}
        </button>
        {#if confirmBatchDelete}<button disabled={deleting} on:click={() => (confirmBatchDelete = false)}>取消</button>{/if}
      </div>
    {/if}
    {#if loading}
      <p class="empty">正在加载…</p>
    {:else}
      {#each groups as group}
        <p class="day">{historyDayLabel(group.day)}</p>
        {#each group.items as task}
          <button
            disabled={deleting}
            class:on={selected?.task.id === task.id}
            class:batch-selected={selectedIds.includes(task.id)}
            on:click={() => select(task)}
          >
            <input
              class="row-select"
              type="checkbox"
              value={task.id}
              bind:group={selectedIds}
              disabled={deleting}
              on:click|stopPropagation
              on:change={() => (confirmBatchDelete = false)}
              aria-label={`选择 ${task.name}`}
            />
            <span class="task-line">
              <span class="checkbox-mark" class:checked={selectedIds.includes(task.id)} aria-hidden="true"></span>
              <strong>{task.name}</strong>
              {#if task.status === 'abandoned'}<span class="badge">已放弃</span>{/if}
              {#if hasDidaLink(task)}<span class="badge dida {didaStatusClass(task)}">{didaStatusText(task)}</span>{/if}
            </span>
            <span class="task-meta">
              <span>净 {fmtHMS(task.net_seconds)} · 预计 {fmtHMS(task.est_seconds)}</span>
              <em class:over={deviation(task) > 0}>{deviationText(task)}</em>
            </span>
          </button>
        {/each}
      {:else}
        <p class="empty">暂无历史任务</p>
      {/each}
    {/if}
  </aside>

  <div
    class="resize-handle"
    role="separator"
    aria-orientation="vertical"
    aria-label="调整历史列表宽度"
    title="拖动调整历史列表宽度"
    class:active={resizingSidebar}
    on:pointerdown={startSidebarResize}
  ></div>

  <section>
    {#if error}<p class="error">{error}</p>{/if}
    {#if detailLoading}
      <p class="empty">正在加载详情…</p>
    {:else if selected}
      <div class="heading">
        <h3>{selected.task.name}</h3>
        {#if selected.task.status === 'abandoned'}<span class="badge">已放弃</span>{/if}
      </div>
      {#if hasDidaLink(selected.task)}
        <div class="dida-status">
          <span class="badge dida {didaStatusClass(selected.task)}">{didaStatusText(selected.task)}</span>
          {#if selected.task.dida_synced_at}<small>回写时间 {localTime(selected.task.dida_synced_at)}</small>{/if}
          {#if canRetryDida(selected.task)}
            <button disabled={retryingDida} on:click={() => { if (selected) retryDida(selected.task) }}>
              {retryingDida ? '正在重试…' : '重试回写'}
            </button>
          {/if}
          {#if selected.task.dida_sync_error}<p class="dida-error">{selected.task.dida_sync_error}</p>{/if}
        </div>
      {/if}
      <div class="delete-actions">
        <button disabled={deleting} on:click={exportSelected}>{exporting ? '正在导出…' : '导出'}</button>
        <button disabled={deleting} on:click={removeSelected}>{deleting ? '正在删除…' : confirmDeleteId === selected.task.id ? '确认删除' : '删除'}</button>
        {#if confirmDeleteId === selected.task.id}
          <span>仅从历史列表隐藏，轨迹保留。</span>
          <button disabled={deleting} on:click={() => (confirmDeleteId = null)}>取消</button>
        {/if}
      </div>
      <div class="stats">
        <span><small>净时长</small>{fmtHMS(selected.task.net_seconds)}</span>
        <span><small>墙钟</small>{fmtHMS(wallSeconds)}</span>
        <span><small>预计</small>{fmtHMS(selected.task.est_seconds)}</span>
        <span class:over={deviation(selected.task) > 0}>
          <small>偏差</small>{deviationText(selected.task)}
        </span>
      </div>
      <p class="pause-stats">暂停 {timeline.pauseCount} 次 / 共 {fmtHMS(timeline.pauseSeconds)}（占 {durationPercent(timeline.pauseSeconds, wallSeconds)}%）</p>
      <TimelineBar segments={timeline.segments} {wallSeconds} />
      <div class="segments">
        {#each timeline.segments as segment}
          <p class="seg">
            <span class="kind {segment.kind === 'work' ? 'work' : segment.kind === 'pause' ? 'pause' : 'other'}">
              {kindLabel(segment.kind)}
            </span>
            <span>{localTime(segment.started_at)} → {localTime(segment.ended_at)}<br />{fmtHMS(segmentSeconds(segment))}（占 {durationPercent(segmentSeconds(segment), wallSeconds)}%）</span>
          </p>
        {:else}
          <p class="empty">暂无时间段记录</p>
        {/each}
      </div>
    {:else}
      <p class="empty centered">选择左侧任务查看轨迹</p>
    {/if}
  </section>
</div>

<style>
  .history {
    display: grid;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    color: #f0f0f0;
    background: #1e1e22;
  }
  aside {
    min-width: 0;
    min-height: 0;
    padding: 14px 10px;
    overflow-y: auto;
    border-right: 1px solid rgba(255, 255, 255, 0.1);
    background: #242429;
  }
  .list-header { display: flex; align-items: center; justify-content: space-between; gap: 6px; margin: 0 6px 8px; }
  h2 { margin: 0; font-size: 16px; }
  .batch-select { display: inline-flex; align-items: center; gap: 3px; color: #aeb2b8; font-size: 10px; cursor: pointer; }
  .batch-actions { display: flex; flex-wrap: wrap; gap: 4px; margin: 0 6px 10px; }
  .batch-actions button { cursor: pointer; font-size: 10px; }
  .export-range { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; margin: 0 6px 10px; }
  .export-range label { display: grid; gap: 2px; min-height: 0; color: #aeb2b8; font-size: 9px; }
  .export-range input { width: 100%; min-width: 0; height: 22px; padding: 1px 3px; font-size: 10px; }
  .export-range button { grid-column: 1 / -1; height: 22px; cursor: pointer; font-size: 10px; }
  .export-range button:disabled { cursor: default; opacity: 0.5; }
  .range-error { margin: -6px 6px 8px; color: #ffb2ab; font-size: 9px; }
  .selection-preview { margin: -6px 6px 8px; color: #a5d7ba; font-size: 9px; }
  .selection-preview.confirmed { color: #7bd88f; font-weight: 650; }
  .resize-handle {
    width: 6px;
    min-width: 6px;
    cursor: col-resize;
    background: transparent;
    border-right: 1px solid rgba(255,255,255,0.08);
    touch-action: none;
    user-select: none;
  }
  .resize-handle:hover, .resize-handle.active { background: rgba(120,180,255,0.18); }
  .day { margin: 12px 6px 5px; color: #9398a0; font-size: 10px; font-weight: 700; white-space: normal; }
  aside button {
    position: relative;
    display: flex;
    width: 100%;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    border: 0;
    border-radius: 6px;
    color: inherit;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  aside button:hover { background: rgba(255, 255, 255, 0.06); }
  aside button.on { background: rgba(75, 142, 100, 0.25); }
  aside button.batch-selected { box-shadow: inset 2px 0 0 #39a96b; }
  .row-select {
    position: absolute;
    top: 0;
    left: 0;
    width: 20%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
    z-index: 1;
  }
  .row-select:focus-visible + .task-line { outline: 1px solid rgba(255, 255, 255, 0.55); outline-offset: 1px; }
  .checkbox-mark {
    flex: none;
    width: 10px;
    height: 10px;
    border: 1px solid rgba(255, 255, 255, 0.45);
    border-radius: 2px;
    background: transparent;
  }
  .checkbox-mark.checked { border-color: #39a96b; background: #39a96b; }
  .task-line, .heading { display: flex; min-width: 0; align-items: center; gap: 6px; }
  .task-line strong {
    min-width: 0;
    font-size: 12px;
    line-height: 1.35;
    overflow-wrap: anywhere;
    white-space: normal;
  }
  .task-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
    width: 100%;
    justify-content: space-between;
    color: #aeb2b8;
    font-size: 10px;
  }
  .task-meta span, .task-meta em { max-width: 100%; overflow-wrap: anywhere; }
  em { color: #7fc89a; font-style: normal; }
  .over { color: #ef7b70 !important; }
  .badge { flex: none; padding: 2px 5px; border-radius: 999px; color: #f0aaa4; background: rgba(207, 87, 77, 0.2); font-size: 9px; }
  .badge.dida { color: #a5d7ba; background: rgba(57, 169, 107, 0.2); }
  .badge.dida.pending { color: #f3c272; background: rgba(241, 196, 15, 0.16); }
  .badge.dida.failed { color: #ffb2ab; background: rgba(207, 87, 77, 0.22); }
  .dida-status { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 8px; color: #aeb2b8; font-size: 10px; }
  .dida-status button { height: 20px; padding: 1px 6px; cursor: pointer; font-size: 10px; }
  .dida-status button:disabled { cursor: default; opacity: 0.55; }
  .dida-error { flex-basis: 100%; margin: 3px 0 0; color: #ffb2ab; font-size: 10px; word-break: break-word; }
  section { min-width: 0; min-height: 0; padding: 18px; overflow-y: auto; }
  h3 { margin: 0; font-size: 18px; }
  .delete-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 10px; color: #aeb2b8; font-size: 10px; }
  .delete-actions button { cursor: pointer; }
  .stats { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; margin-top: 14px; }
  .stats span { padding: 8px; border-radius: 6px; background: rgba(255, 255, 255, 0.055); font-size: 12px; }
  .stats small { display: block; margin-bottom: 3px; color: #969ba3; font-size: 9px; }
  .pause-stats { color: #aeb2b8; font-size: 11px; }
  .segments { margin-top: 14px; }
  .seg { display: flex; align-items: center; gap: 8px; margin: 0; padding: 7px 0; border-bottom: 1px solid rgba(255, 255, 255, 0.07); color: #b8bcc2; font-size: 10px; }
  .kind { min-width: 34px; padding: 2px 4px; border-radius: 3px; color: #fff; text-align: center; }
  .kind.work { background: #39a96b; }
  .kind.pause { background: #7f8790; }
  .kind.other { background: #cf574d; }
  .empty { color: #90959d; font-size: 12px; }
  .centered { margin-top: 40%; text-align: center; }
  .error { padding: 8px; border-radius: 5px; color: #ffb2ab; background: rgba(207, 87, 77, 0.15); font-size: 11px; }
</style>
