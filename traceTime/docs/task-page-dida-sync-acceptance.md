# 任务页与滴答同步验收清单

范围：任务页、待计时队列、手动滴答同步、忽略/导入、完成后回写、失败重试、提醒强调和误触防护。
状态：以下各项已由自动化测试覆盖；本清单不代表已经执行人工 GUI 验收。

## 任务页与入口

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| TP-01 | `#tasks` 打开任务页，默认在“待完成任务” | `tests/task-page.test.ts` 覆盖路由映射；构建通过 |
| TP-02 | `#history` 兼容打开任务页并激活“历史任务” | `tests/task-page.test.ts` 覆盖路由映射；构建通过 |
| TP-03 | 两个标签为“待完成任务”“历史任务” | `TaskView.svelte` 渲染；`pnpm check`、`pnpm build` 通过 |
| TP-04 | 小组件空闲/计时视图提供轻量“任务”入口 | `TaskForm.svelte` 与 `WidgetRunning.svelte`；未中断当前任务，仅调用既有 `open_history` |
| TP-05 | 历史列表、详情、时间线、暂停记录、时长占比、批量删除、导出保留 | 既有 `HistoryView` 未删除核心功能；既有历史测试通过 |

## 待计时队列

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| QU-01 | 手动新增队列：标题必填，备注、预计分钟、标签、目标日期可选 | `PendingTasksView.svelte` 前端校验；`tracker::pending_crud_validates_and_dedupes_dida_ids` |
| QU-02 | 队列展示来源标记“手动”/“滴答” | `PendingTasksView.svelte` |
| QU-03 | 支持编辑、删除、显式开始；无自动开始逻辑 | 后端仅 `start_pending_task` 显式创建；队列 UI 无自动调用；Rust 队列测试通过 |
| QU-04 | 已有 running/paused 任务时开始被阻塞，错误可见且队列/轨迹不变 | `tracker::blocked_start_does_not_mutate_queue_or_tasks`；UI 在失败后重新加载队列 |
| QU-05 | 滴答任务开始后继承 project/task ID | `tracker::start_pending_task_inherits_dida_ids` |
| QU-06 | 队列开始后从队列移除并创建正式任务 | `tracker::start_pending_task_creates_linked_task_and_removes_queue_row` |

## 手动滴答同步

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| DI-01 | 支持今天、明天、自定义范围、不限日期 | `DidaCandidatesPanel.svelte` 生成 dueFrom/dueTo；`dida::filter_and_member_args_match_installed_cli_contract` |
| DI-02 | 候选可按标题、备注、项目、任务 ID、负责人、截止日期本地过滤 | `DidaCandidatesPanel.svelte` |
| DI-03 | CLI 未登录、缺失、超时、解析失败、网络失败显示具体错误 | `DidaError` 类型化错误；`tests/api.test.ts` 与 Rust `candidate_errors_are_typed` |
| DI-07 | 设置可检测 CLI；缺失时显示安装/登录命令和官方帮助 | 设置页 CLI 状态；Rust `cli_status_reports_installed_and_login_state` |
| DI-04 | 负责人优先按项目成员 `self=true` 判断；配置用户名仅在成员查询不可用时兜底，未知负责人有标记 | `dida::member_self_wins_over_configured_display_name`、`member_self_is_used_without_username_and_unknown_owner_is_flagged`、项目成员查询 |
| DI-08 | 解析重复 `content` 字段时保留首个非空备注，避免 CLI 输出导致任务内容为空 | `dida::duplicate_empty_content_keeps_first_nonempty_note` |
| DI-09 | CLI 失败但错误写在 stdout 时，同步界面仍显示原始错误而不是“未提供错误信息” | `dida::cli_failure_classification_detects_login_errors` |
| DI-10 | 今天/明天/自定义使用带本地时区的 ISO 边界，按滴答截止时间过滤；UTC 截止时间换算成本地日期后导入 | `dida::local_day_bound`、`Tracker::dida_due_local_day`、`DidaCandidatesPanel.svelte` |
| DI-11 | 裸命令先查应用 PATH，再查找 `~/.local/bin`、Homebrew 和常见系统目录；显式路径保持不变 | `dida::resolve_cli_path_with` 及对应 Rust 测试 |
| DI-05 | 候选只进入候选列表；导入后才进入队列 | 后端 `list_dida_candidates` 不写库；`import_dida_candidates` 才写入 |
| DI-06 | 导入去重，避免与队列/正式任务/忽略列表重复 | `tracker::candidate_import_is_idempotent_and_respects_ignore_and_links` |

## 忽略与恢复

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| IG-01 | 候选可勾选忽略 | `DidaCandidatesPanel.svelte`；Rust 忽略测试通过 |
| IG-02 | 忽略记录按 project+task 唯一并持久化 | `tracker::ignore_list_persists_by_project_and_task` |
| IG-03 | 已忽略任务可查看并取消忽略 | 新增 `delete_dida_ignored_task` IPC；`tests/task-page.test.ts` 覆盖参数绑定；UI 有“取消忽略” |

## 完成回写与重试

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| WB-01 | 本地完成先落库，回写失败不影响本地完成 | `tracker::local_finish_succeeds_even_when_dida_writeback_fails`、`failed_writeback_keeps_local_state_done_and_records_error` |
| WB-02 | 成功/失败状态、时间和错误保存在任务 DTO | Rust 回写测试；`HistoryView` 使用 snake_case 字段 |
| WB-03 | 滴答内容只追加一次确定性摘要，含 traceTime ID 防重复 | `dida::summary_is_deterministic_and_contains_all_fields`、`summary_marker_prevents_duplicate_content` |
| WB-04 | 失败后历史任务可重试回写 | `tracker::retry_rejects_unlinked_and_unfinished_tasks`；`HistoryView` 提供重试按钮 |
| WB-05 | 未启用回写或未带 project/task ID 的完成任务不回写 | `tracker::disabled_sync_and_unlinked_tasks_do_not_write_back` |

## 提醒强调与误触防护

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| RE-01 | warn/near/due/overdue 分档变色、加粗、放大且行高稳定 | `WidgetRunning.svelte` 级别样式；`tests/widget-render.test.ts` |
| RE-02 | running/paused 动作按钮有最小宽度、间距和稳定高度 | `WidgetRunning.svelte` `.actions` 样式；`tests/widget-render.test.ts` 通过 |
| RE-03 | 完成和放弃均有二次确认，任务变更/错误后重置确认 | `WidgetRunning.svelte`；既有渲染测试 |
| RE-04 | 铃声有五种、全局音量可调、各阶段可试听；支持 ≤5 秒且 ≤1MB 的自定义 MP3；到期/超时也支持应用内声音 | `reminder.ts`、`settings.ts`、`SettingsView.svelte`、`ReminderConfig` |
| EX-01 | 历史任务可按日期范围导出；单天导出起止同日 | `HistoryView.svelte`、`taskLocalDay`、`tests/history.test.ts` |
| EX-02 | 日期范围需先“确定选择”；确认后只勾选范围内任务，历史列表仍显示全部；导出使用当前勾选结果 | `selectTaskIdsByDateRange`、`HistoryView.svelte`、`tests/history.test.ts` |
| EX-04 | 取消选择后清空勾选；历史列表始终显示全部，不因日期选择隐藏详情列表 | `HistoryView.svelte` 选择状态 |
| EX-03 | 历史列表宽度可拖动并持久化；日期完整显示，任务名可换行 | `HistoryView.svelte`、`HISTORY_SIDEBAR_WIDTH_KEY` |

## 设置与界面缩放

| 编号 | 验收项 | 验收方法/依据 |
| --- | --- | --- |
| UI-01 | 界面字体缩放支持 80%–150%，默认 100%，快捷值可用 | `ui_font_scale` 设置、`SettingsView.svelte` |
| UI-02 | 保存后通过 IPC 广播立即应用；小组件、任务页和设置页同步缩放 | `set_ui_font_scale`、`ui-font-scale-changed`、`applyUiFontScale` |

## 已执行验证

- `pnpm test`
- `pnpm check`
- `pnpm build`
- `cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`

## 未执行验证

- 未在真实滴答账号上执行人工 GUI 同步、导入、完成回写或重试验收。
- 未人工确认 macOS/Tauri 窗口中任务页、小组件按钮和长列表的视觉布局。
