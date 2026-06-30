# Agent Desktop — Claude 规约体系设计

**日期**: 2026-06-30
**范围**: 本仓 `.claude/` 整套规约（rules / skills / commands / agents / workflows / hooks）+ CLAUDE.md 改造
**基调**: 强执行型 · 项目专属 · 中文为主 · 轻量严格

---

## 1. 设计目标

为 agent-desktop 仓库建立一套企业级 Claude 规约体系，使得：

1. **高频高危动作**（IPC 改写、capabilities 改动、keyring 改动、token 泄露风险）由 hooks 在写入前**自动阻断**——不依赖 LLM 自觉。
2. **业务流变更**（新增命令、新增 plugin、改 SSE 协议）由 skills 提供**确定性 checklist**——不靠记忆。
3. **PR 审查、阶段规划**由 subagent + workflow 提供**独立视角**——减少单人偏差。
4. **CLAUDE.md** 退化为「**索引 + 硬边界**」——所有细节下沉到 `.claude/rules/`、`docs/superpowers/specs/`。

---

## 2. 现状盘点

### 已存在（保留/优化）
- `.claude/settings.local.json` — 个人权限白名单
- `.claude/skills/agent-desktop-{add-ipc-command, sse-streaming, tauri-plugin, secret-and-auth, verify-before-done, stage-planning}.md` — 6 个 skills
- `.claude/commands/{verify, ipc-status}.md` — 2 个 commands
- `CLAUDE.md` — 10 节 ~250 行（过长，需要改造）

### 缺失（本次新增）
- Rules 层（不可违反的军规）
- Subagent（专项审查/规划）
- Workflow（复合流水线）
- Hooks（执行层门禁）
- 2 个 commands：`/stage-plan`、`/route-check`

---

## 3. 总体架构（7 维分层）

```
.claude/
├── settings.json              # [新] hooks 门禁矩阵（强制执行层）
├── settings.local.json        # [保留] 个人权限白名单
│
├── rules/                     # [新] 6 条军规（不可违反）
│   ├── 00-index.md            # 索引
│   ├── 01-no-business-logic.md
│   ├── 02-tokens-rust-only.md
│   ├── 03-ipc-architecture.md
│   ├── 04-stage-boundary.md
│   ├── 05-secret-redaction.md
│   └── 06-verification-required.md
│
├── skills/                    # [已有 6 个，统一小幅优化]
│
├── commands/                  # [已有 2 + 新 2]
│   ├── verify.md
│   ├── ipc-status.md
│   ├── stage-plan.md          # [新]
│   └── route-check.md         # [新]
│
├── agents/                    # [新] 4 个 subagent
│   ├── rust-reviewer.md
│   ├── ts-reviewer.md
│   ├── security-auditor.md
│   └── stage-planner.md
│
├── workflows/                 # [新] 2 个复合流水线
│   ├── review-changes.md
│   └── security-audit.md
│
└── hooks/                     # [新] 8 个执行脚本
    ├── README.md
    ├── pre-edit-ipc-shape.sh
    ├── pre-edit-capabilities.sh
    ├── pre-edit-rust-secrets.sh
    ├── block-direct-fetch.sh
    ├── block-token-leak.sh
    ├── post-edit-router-gen.sh
    ├── post-edit-cargo-check.sh
    └── session-verify-reminder.sh
```

---

## 4. Rules 层（6 条军规）

每条 ≤ 30 行，结构：`# 规则名` + `## 规则` + `## 触发场景` + `## 反例` + `## 自动检查`。

### 4.1 01-no-business-logic
- **规则**: 本仓不写业务逻辑。Agent 编排、知识检索、模型调用全部在 Java 后端。
- **触发**: 任何"调用模型 / 检索知识库 / 持久化会话"的功能提案。
- **反例**: 在 `src/features/chat/` 直接调 OpenAI API。
- **自动检查**: 无（语义层面，由 brainstorming skill 拦截）。

### 4.2 02-tokens-rust-only
- **规则**: `access_token` / `refresh_token` 只在 Rust keyring。前端不持有、不打印、不入 URL。
- **触发**: `src/**` 内出现 `_token` 字面量；`localStorage.setItem` 含 token；URL 含 `?token=`。
- **反例**: `login` 响应把 `access_token` 带回 React。
- **自动检查**: `block-token-leak.sh` PreToolUse。

### 4.3 03-ipc-architecture
- **规则**: 任何后端调用必须经 `api-client.ts → tauri-bridge.call<T> → commands/*.rs → services/*`。
- **触发**: 前端 `fetch(http`、新增 `invoke(...)`、新增 `#[tauri::command]`。
- **反例**: `src/components/AgentList.tsx` 直接 `fetch("http://localhost:8080/agents")`。
- **自动检查**: `block-direct-fetch.sh` PreToolUse + `pre-edit-ipc-shape.sh`。

### 4.4 04-stage-boundary
- **规则**: Stage A/B/C/D 不混做。stub 留给目标 stage。
- **触发**: 在 Stage B 阶段尝试实现 chat 流式 UI；在 Stage C 阶段写 Vitest。
- **反例**: 把 `Err(AppError::Internal("list_agents: Stage C"))` 替换成真实实现，但当前还在 Stage B。
- **自动检查**: 无（由 stage-planner agent 兜底）。

### 4.5 05-secret-redaction
- **规则**: 日志含 password/token/secret 字段必须过 `redact()`。
- **触发**: `tracing::info!(... password = ..., token = ...)` 等调用。
- **反例**: `tracing::info!("login attempt for {}", password);`
- **自动检查**: `block-token-leak.sh` 覆盖字符串层；代码层由 security-auditor agent 兜底。

### 4.6 06-verification-required
- **规则**: 完成声明必须基于已执行命令输出（pnpm typecheck / biome / cargo check / cargo test）。
- **触发**: 用户问"做完了吗"、"可以提 PR 吗"。
- **反例**: "改完了，应该可以了。"
- **自动检查**: `session-verify-reminder.sh` 在 Stop 时提醒未跑 `/verify`。

---

## 5. Skills 层（保留 6 个，统一优化）

| Skill | 状态 | 优化点 |
|---|---|---|
| agent-desktop-add-ipc-command | 保留 | 加 When NOT、Pause with、Pair with |
| agent-desktop-sse-streaming | 保留 | 同上 |
| agent-desktop-tauri-plugin | 保留 | 同上 |
| agent-desktop-secret-and-auth | 保留 | 同上 |
| agent-desktop-verify-before-done | 保留 | 同上 |
| agent-desktop-stage-planning | 保留 | 同上 |

**统一优化**：
- 顶部加 `## When NOT to use this skill`
- 末尾加 `## Pair with`（点对点关联）
- YAML `description` 改为「动词开头 + 触发关键词」格式

---

## 6. Commands 层（4 个）

### 6.1 /verify（已存在）
保持不变。

### 6.2 /ipc-status（已存在）
保持不变。

### 6.3 /stage-plan（新）
- **触发**: `用户: /stage-plan C` 或 `用户: 帮我规划 Stage C`
- **行为**:
  1. 读 `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` 相关章节
  2. 读 `docs/superpowers/plans/2026-06-30-agent-desktop-stage-c.md`（如存在）
  3. 调用 `stage-planner` subagent 拆任务
  4. 输出 plan 文件路径 + 任务清单
- **输出**: `docs/superpowers/plans/YYYY-MM-DD-agent-desktop-stage-{x}.md`

### 6.4 /route-check（新）
- **触发**: `用户: /route-check` 或 改了 routes 后
- **行为**:
  1. 扫描 `src/routes/` 列出文件
  2. 解析 `src/routeTree.gen.ts` 列出已注册
  3. 比对：缺失路由（fs 有 + gen 无）、孤儿路由（gen 有 + fs 无）
  4. 输出一致性表 + 修复命令（`pnpm router:gen`）
- **输出**: 表格 + `pnpm router:gen` 是否需执行

---

## 7. Subagent 层（4 个）

### 7.1 rust-reviewer
- **模型**: sonnet
- **工具**: R/O（Read, Grep, Glob, Bash 只读）
- **职责**:
  - 检查 Rust IPC（commands / services / lib.rs）
  - 错误路径（AppError 使用、redact 调用）
  - keyring 集成（仅 access/refresh 两槽）
  - SSE 流式（StreamEvent tag 命名、Channel 语义）
  - Tauri capability 4 文件一致性（Cargo.toml / tauri.conf.json / capabilities / lib.rs）
- **输出**: PR 评论或审计报告（带文件:行号 + 建议）

### 7.2 ts-reviewer
- **模型**: sonnet
- **工具**: R/O
- **职责**:
  - TypeScript strict + noUncheckedIndexedAccess + exactOptionalPropertyTypes
  - 跨层类型契约（Rust struct ↔ TS interface）
  - TanStack Router 一致性
  - TanStack Query key 规范
  - i18n key 完整性（zh-CN / en 同步）
  - 路径别名 `@/*` 使用
- **输出**: 审查报告

### 7.3 security-auditor
- **模型**: opus
- **工具**: R/O + Bash（只读）
- **职责**:
  - 凭证流：token 只在 Rust、keyring service 一致
  - CSP：`tauri.conf.json` 不含 `unsafe-eval`、CDN 列入白名单
  - Tauri 权限矩阵：不含 `shell:allow-execute`、`fs:default` 等黑名单项
  - 日志泄露：扫描 password/token/secret 字面量
  - URL token：检查所有 http 调用 URL 不含 query token
- **输出**: P0/P1/P2 分级问题清单

### 7.4 stage-planner
- **模型**: sonnet
- **工具**: R/W（仅 `docs/superpowers/plans/`）
- **职责**:
  - 读 spec 章节
  - 拆任务为 checklist
  - 生成 Stage plan 文件（镜像 Stage B 模板）
  - 输出 task brief 数（与 sdd 兼容）
- **输出**: 完整 plan 文件 + 任务编号建议

---

## 8. Workflow 层（2 个）

### 8.1 review-changes
- **触发**: PR 创建 / `用户: 帮我审一下当前 diff`
- **流程**:
  1. Phase 1 - Discover: 列出 changed files
  2. Phase 2 - Review (parallel):
     - `rust-reviewer` 处理 `src-tauri/**`
     - `ts-reviewer` 处理 `src/**`
     - 若 diff 含 secrets.rs / capabilities / CSP → 叠加 `security-auditor`
  3. Phase 3 - Synthesize: 合并报告，去重，按 P0/P1/P2 分级
- **输出**: `docs/superpowers/reviews/YYYY-MM-DD-{branch}.md`

### 8.2 security-audit
- **触发**: Stage C/D 上线前 / 季度安全审查
- **流程**:
  1. Phase 1 - Sweep: security-auditor 全量扫描
  2. Phase 2 - Verify: 每个 P0/P1 finding 由独立 verifier 复核
  3. Phase 3 - Report: 写入 `docs/superpowers/audits/YYYY-MM-DD-security.md`
- **输出**: 完整审计报告 + 修复优先级

---

## 9. Hooks 层（8 个，强执行）

所有 hooks 用 **deny 模式**（命中 exit 2），非 deny 模式易被静默忽略。

| # | 事件 | 匹配 | 行为 |
|---|---|---|---|
| 1 | PreToolUse (Edit/Write) | `src/lib/api-client.ts` | 校验 args shape（`req:` 包装、camelCase↔snake_case） |
| 2 | PreToolUse (Edit/Write) | `src-tauri/capabilities/default.json` | 校验 plugin 在 Cargo.toml + lib.rs 都有 init |
| 3 | PreToolUse (Edit/Write) | `src-tauri/src/services/secrets.rs` | 必须含 `#[cfg(test)] mod tests` |
| 4 | PreToolUse (Edit/Write) | `src/**/*.{ts,tsx}` | 禁止 `fetch(http`、`new EventSource(`、`XMLHttpRequest(` |
| 5 | PreToolUse (Edit/Write) | `src/**/*.{ts,tsx}` | 禁止 `access_token` / `refresh_token` 字面量 |
| 6 | PostToolUse (Edit) | `src/routes/**` | 自动跑 `pnpm router:gen` |
| 7 | PostToolUse (Edit) | `src-tauri/src/**` | 后台跑 `cargo check`，失败时阻断后续 |
| 8 | Stop | 任意 | 提醒是否已跑 `/verify` |

**关键**：所有 hook 脚本必须放在 `.claude/hooks/`，配置在 `.claude/settings.json` 的 `hooks` 字段。

---

## 10. CLAUDE.md 改造

### 改造前（10 节 ~250 行）
- 内容大量与 design spec 重复
- 缺少对 `.claude/rules/`、`agents/`、`workflows/` 的索引
- skills/commands/hooks 没有入口

### 改造后（约 80 行）
保留：
- 1. 项目定位与硬边界（精简）
- 2. 技术栈速查（一张表）
- 3. 目录结构（事实表）
- 4. 分层硬规约（IPC 走向一句话 + 链接到 rules/03）

新增：
- 5. **Quick Links 表**（链向 `.claude/rules/`、`.claude/skills/`、`.claude/commands/`、`.claude/agents/`、`.claude/workflows/`、`.claude/hooks/`）
- 6. 命令与脚本（保留）
- 7. 工作流（保留）

下沉：
- 设计 spec 重复的细节 → `docs/superpowers/specs/`
- 安全规则细节 → `.claude/rules/02-tokens-rust-only.md`
- IPC 详细流程 → `.claude/skills/agent-desktop-add-ipc-command.md`

---

## 11. 实施计划

按以下顺序产出文件（避免依赖冲突）：

1. **Phase 1 — Rules 层**（7 个文件，原子性强）
2. **Phase 2 — Skills 优化**（6 个文件，统一改 3 处）
3. **Phase 3 — Commands 新增**（2 个文件）
4. **Phase 4 — Subagent**（4 个文件）
5. **Phase 5 — Workflow**（2 个文件）
6. **Phase 6 — Hooks**（8 个脚本 + 1 README + settings.json）
7. **Phase 7 — CLAUDE.md 改造**（1 个文件，最后做）

每 Phase 完成后用 `/verify` 验证（针对已改部分）。

---

## 12. 验证清单

完成后必须可回答：

1. ✅ `.claude/rules/` 有 7 个文件（00 索引 + 6 军规）
2. ✅ `.claude/skills/` 有 6 个文件，每个含 `When NOT` + `Pair with`
3. ✅ `.claude/commands/` 有 4 个文件
4. ✅ `.claude/agents/` 有 4 个文件
5. ✅ `.claude/workflows/` 有 2 个文件
6. ✅ `.claude/hooks/` 有 8 个脚本 + README
7. ✅ `.claude/settings.json` 配置 8 个 hook
8. ✅ CLAUDE.md 精简到 ≤ 100 行
9. ✅ `pnpm typecheck` 通过
10. ✅ `cargo check` 通过
11. ✅ 手动测试：触发 `block-token-leak.sh`（在 src/ 写一行 `const t = "access_token"`）应被阻断

---

## 13. 范围外（不做）

- ❌ 重写现有 6 个 skills 的核心内容（仅统一格式）
- ❌ 修改 design spec（`docs/superpowers/specs/2026-06-30-agent-desktop-design.md`）
- ❌ Stage C/D 业务实现
- ❌ Vitest / Playwright 配置（属 Stage D）
- ❌ GitHub Actions CI（属 Stage D）
- ❌ 国际化新语言（仅维护现有 zh-CN / en）