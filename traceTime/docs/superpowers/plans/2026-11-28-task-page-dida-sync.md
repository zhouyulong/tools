# 任务页与滴答同步实施计划

> For agentic workers: execute tasks independently, run focused tests before broader validation, and do not rewrite historical trajectory tables.

**Goal:** Build a task page with a unified pending-timer queue, manual/dida sources, manual DIDA sync, and completion write-back.
**Architecture:** SQLite v10 adds queue/ignore/task-link tables and columns. Rust owns queue CRUD, DIDA CLI invocation, filtering, import, and write-back. Svelte upgrades history into a two-tab task page and consumes typed IPC APIs.
**Tech Stack:** Tauri 2, Rust, rusqlite, Svelte 5, TypeScript, Vitest, Cargo test.
**Spec:** `docs/superpowers/specs/2026-11-28-task-page-dida-sync-design.md`

## Global Constraints
- Single active timer remains enforced.
- Queue items never auto-start.
- Historical events/segments remain append-only.
- DIDA tokens are never stored or read.
- Local completion must succeed even if DIDA write-back fails.
- `#history` must remain compatible.
- Completion/abandon actions must be spaced and confirmed.

### Task 1: Reminder emphasis and safe actions
Files: `src/components/WidgetRunning.svelte`, focused frontend checks.
- Add level classes `warn`, `near`, `due`, `overdue` with font-weight/size increases and stable line-height.
- Increase action button padding/min-width and inter-button spacing.
- Add completion confirmation state; keep existing abandon confirmation; reset on task change/error.
- Run `pnpm check`.

### Task 2: Pending queue persistence and IPC
Files: `src-tauri/src/store.rs`, `src-tauri/src/tracker.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `src/lib/api.ts`, `tests/api.test.ts`.
- Add migration v10 for `pending_tasks`, `dida_ignored_tasks`, task source/link/status columns.
- Define DTOs: `PendingTaskDto { id,title,note,estSeconds,tag,targetDate,source,didaProjectId,didaTaskId,createdAt,updatedAt }`.
- Tracker methods: list/create/update/delete/start pending; enforce single active timer and preserve queue data on blocked start.
- IPC: `list_pending_tasks`, `create_pending_task`, `update_pending_task`, `delete_pending_task`, `start_pending_task`.
- Test: migration, CRUD, dedupe, start creates task and removes queue row; blocked start does not mutate.

### Task 3: DIDA sync backend
Files: new `src-tauri/src/dida.rs`, tracker/store/commands/main, `src/lib/api.ts`, tests.
- Add injectable CLI runner; parse `dida task search --json --due-from --due-to --status 0` without shell interpolation.
- Define candidate/project/user DTOs; filter by configured username or member `self`, mark unknown owner.
- Add ignore/list/candidates/import IPC; dedupe by project+task and by queue/started links.
- Return typed sync errors instead of guessing token state.
- Test parsing, username/member filtering, ignore filtering, dedupe, import idempotency, malformed output.

### Task 4: Completion write-back
Files: `src-tauri/src/dida.rs`, `src-tauri/src/tracker.rs`, commands, `src/lib/api.ts`, tests.
- After local finish commits, if linked and enabled, asynchronously update status and append deterministic traceTime summary block.
- Store pending/success/failed plus timestamp/error; append `dida_sync_succeeded` / `dida_sync_failed` events only.
- Detect existing `TraceTime ID` marker to avoid duplicate content.
- Add retry IPC and history detail status fields.
- Test local finish succeeds when runner fails; retry writes once and avoids duplicate summary.

### Task 5: Task page and queue UI
Files: `src/App.svelte`, new `src/components/TaskView.svelte`, `PendingTasksView.svelte`, `DidaCandidatesPanel.svelte`, `HistoryView.svelte`, `WidgetView/TaskForm/WidgetRunning`, `src/lib/api.ts`, tests.
- Route `#tasks`; keep `#history` opening history tab.
- Add two tabs and widget “任务” action replacing/retitling history action.
- Pending tab: manual form, source badges, filters, edit/delete/start, candidate import/ignore panel.
- History tab: preserve existing features and show DIDA retry state.
- Run `pnpm test && pnpm check`.

### Task 6: Settings and docs
Files: `src/components/SettingsView.svelte`, `src/lib/*`, README, design/acceptance docs.
- Add sync enabled, CLI path, username, connection test, ignored-task management.
- Update build/use instructions and acceptance cases.
- Run full `pnpm test`, `pnpm check`, `pnpm build`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

### Task 7: Final integration
- Resolve integration issues, ensure no dead_code warnings, verify migrations from v9.
- Run full validation and prepare one feature commit (excluding unrelated work).
