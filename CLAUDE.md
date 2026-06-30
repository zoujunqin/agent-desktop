# CLAUDE.md — Agent Desktop 项目规则

> Tauri 2 + React 19 桌面应用。本仓库为**纯客户端**，后端是独立的 Java 项目。
> 完整设计：`docs/superpowers/specs/2026-06-30-agent-desktop-design.md`

---

## 1. 项目定位与硬边界

- **本仓库不写业务逻辑**（规则 01）。Agent 编排、知识检索、模型调用全部在远程 Java 后端。
- 后端是独立 Java 项目（仓库外）。本仓库只负责：桌面 UI、原生集成、安全存储、本地网关层代理到 Java 后端。
- 任何"新业务功能"的提案如果包含模型调用、知识库、会话持久化——立即停手，问用户：这是 Java 后端任务，还是仅限桌面端的桥接任务？

---

## 2. 技术栈速查（详见 design spec §3）

| 层 | 关键选型 | 文件锚点 |
|---|---|---|
| 桌面壳 | Tauri 2.x（stable，Rust edition 2021） | `src-tauri/Cargo.toml` |
| 前端 | React 19.1 + TypeScript 5.6 strict | `tsconfig.app.json` |
| 路由 | TanStack Router（file-based） | `src/routes/`, `routeTree.gen.ts` |
| 数据 | TanStack Query v5 | `src/lib/query-client.ts` |
| 流式 LLM | `@ai-sdk/react` `useChat` + 自定义 transport（SSE 经 Rust） | `src/routes/chat/*`（未来） |
| 样式 | Tailwind v4（**CSS-first**，无 `tailwind.config.js`） | `src/styles/globals.css` |
| 组件 | shadcn/ui（按需 add，本地副本在 `src/components/ui/`） | `components.json` |
| 主题 | next-themes | `src/components/theme-provider.tsx` |
| i18n | i18next + react-i18next + browser-languagedetector | `src/i18n/index.ts` |
| Lint/Format | Biome 2.x（**唯一** linter+formatter，禁 ESLint/Prettier） | `biome.json` |
| Git hooks | lefthook（pre-commit Biome+tsc，pre-push tsc 全量+biome ci） | `lefthook.yml` |
| HTTP (Rust) | reqwest 0.12 + rustls-tls | `src-tauri/src/services/http_client.rs` |
| SSE (Rust) | reqwest-eventsource | `src-tauri/src/services/sse_relay.rs` |
| 安全凭证 | keyring 3（**不用** Stronghold） | `src-tauri/src/services/secrets.rs` |

---

## 3. 目录结构（事实表）

```
agent-desktop/
├── src/                       # React 前端（UI + IPC + 状态）
├── src-tauri/                 # Rust 后端（IPC + 原生 + 网关）
└── docs/superpowers/          # 设计 spec + 阶段计划
```

详见 design spec §4。

---

## 4. 6 条不可违反的军规

完整版见 `.claude/rules/`。速查：

| # | 规则 | 一句话 | 自动检查 |
|---|---|---|---|
| 01 | [no-business-logic](.claude/rules/01-no-business-logic.md) | 本仓不写业务逻辑 | brainstorming |
| 02 | [tokens-rust-only](.claude/rules/02-tokens-rust-only.md) | token 只在 Rust keyring | `block-token-leak.sh` |
| 03 | [ipc-architecture](.claude/rules/03-ipc-architecture.md) | 后端调用走 5 层通路 | `block-direct-fetch.sh` |
| 04 | [stage-boundary](.claude/rules/04-stage-boundary.md) | Stage A/B/C/D 不混做 | stage-planner |
| 05 | [secret-redaction](.claude/rules/05-secret-redaction.md) | 日志敏感字段过 `redact()` | security-auditor |
| 06 | [verification-required](.claude/rules/06-verification-required.md) | 完成声明必须有命令输出 | `/verify` |

**任何代码改动前，先扫一眼相关规则；被 hook 阻断时查阅对应规则文件。**

---

## 5. Claude 规约体系（Quick Links）

### 5.1 Rules（军规）
- [.claude/rules/00-index.md](.claude/rules/00-index.md) — 索引

### 5.2 Skills（流程手册，触发式）
| Skill | 何时触发 |
|---|---|
| [agent-desktop-add-ipc-command](.claude/skills/agent-desktop-add-ipc-command.md) | 加新 Tauri 命令 |
| [agent-desktop-sse-streaming](.claude/skills/agent-desktop-sse-streaming.md) | 改 SSE / StreamEvent / transport |
| [agent-desktop-tauri-plugin](.claude/skills/agent-desktop-tauri-plugin.md) | 加/改 Tauri 2 plugin |
| [agent-desktop-secret-and-auth](.claude/skills/agent-desktop-secret-and-auth.md) | 改 keyring / token / login |
| [agent-desktop-verify-before-done](.claude/skills/agent-desktop-verify-before-done.md) | 完成前自检 |
| [agent-desktop-stage-planning](.claude/skills/agent-desktop-stage-planning.md) | 规划 Stage C/D 切片 |

### 5.3 Commands（显式斜杠命令）
| 命令 | 作用 |
|---|---|
| `/verify` | 跑 pnpm typecheck + lint + cargo check |
| `/ipc-status` | 输出 14 命令注册/导出/消费表 |
| `/stage-plan <C\|D>` | 选 stage + 输出 plan 文件 |
| `/route-check` | 比对 routes/ vs routeTree.gen.ts |

### 5.4 Subagents（独立审查）
| Agent | 职责 |
|---|---|
| [rust-reviewer](.claude/agents/rust-reviewer.md) | Rust IPC + 错误路径 + capability 4 文件 |
| [ts-reviewer](.claude/agents/ts-reviewer.md) | TS strict + 跨层类型契约 + i18n parity |
| [security-auditor](.claude/agents/security-auditor.md) | 凭证 + CSP + capability 黑名单 + 日志泄露 |
| [stage-planner](.claude/agents/stage-planner.md) | 把 spec 拆为可执行 plan |

### 5.5 Workflows（复合流水线）
- [review-changes](.claude/workflows/review-changes.md) — PR/diff 多 agent 并行审查
- [security-audit](.claude/workflows/security-audit.md) — Stage C/D 上线前全量安全审计

### 5.6 Hooks（自动门禁）
- README：[.claude/hooks/README.md](.claude/hooks/README.md)
- 配置：[.claude/settings.json](.claude/settings.json)
- 8 个脚本：5 个 PreToolUse（deny）+ 2 个 PostToolUse（自动 regen/check）+ 1 个 Stop（提醒）

---

## 6. 命令与脚本

| 命令 | 作用 |
|---|---|
| `pnpm dev` | Vite dev（端口 1420） |
| `pnpm tauri dev` | 启动 Tauri 窗口（HMR 接 1421） |
| `pnpm build` | Vite build + `tsc -b` |
| `pnpm tauri build` | 生产打包 |
| `pnpm lint` / `pnpm lint:fix` | Biome check / --write |
| `pnpm typecheck` | `tsc -b`（strict + noUncheckedIndexedAccess + exactOptionalPropertyTypes） |
| `pnpm router:gen` | 重新生成 `routeTree.gen.ts` |
| `cargo test --manifest-path src-tauri/Cargo.toml --lib` | Rust 单元测试 |

---

## 7. 工作流

- **先 plan 后改**：任何 ≥3 文件的改动或新特性 → `superpowers:brainstorming` → `superpowers:writing-plans` → `superpowers:subagent-driven-development`。
- **多任务并行**：`superpowers:dispatching-parallel-agents`。
- **不发明新流程**：Biome 已统一 lint；不装 ESLint/Prettier。Cap'n Proto/Protobuf 未引入，序列化走 serde + serde_json。
- **阶段化交付**：当前是 **Stage B 完成**（基础设施），业务功能（agent CRUD、chat 流式 UI、auth UI、settings sync）属 **Stage C**。

---

## 8. 验证与完成条件

完成任何任务必须能回答：

1. 已跑的验证命令：贴出 `pnpm typecheck`、`pnpm lint`、相关 `cargo test` 的输出。
2. 若改前端：确保 `pnpm tauri dev` 启得起，新功能在窗口里**实测**可见可用。
3. 若改 Rust：在 `src-tauri/` 跑过 `cargo check` 或 `cargo build`。
4. **不要只贴 diff**。完成声明必须基于实际执行的命令输出。

详见 [规则 06](.claude/rules/06-verification-required.md) 和 `agent-desktop-verify-before-done` skill。

---

## 9. Stage 进度（事实，非规约）

- ✅ **Stage A**：最小可启动 Tauri 壳
- ✅ **Stage B**：原生能力 + Rust services + IPC bridge
- ⏳ **Stage C**：业务 API 接 Java 后端、agent CRUD、chat 流式 UI、auth UI、settings 同步
- ⏳ **Stage D**：自动更新签名替换、Vitest + Playwright、CI、cargo-deny

参见：`docs/superpowers/specs/2026-06-30-agent-desktop-design.md`（设计总纲）。

---

## 10. 关键设计约束（必读）

- **唯一可信 spec**：`docs/superpowers/specs/2026-06-30-agent-desktop-design.md`。改架构前先读 spec，再问用户。
- **MCP**：仓库内尚未配任何 MCP server；需要库文档时用 `mcp__plugin_context7_context7__query-docs`。
- **Windows 开发**：环境是 Windows 11 + Git Bash；shell 命令用 Unix 语法（`/dev/null` 而非 `NUL`，路径用 `/` 或转义）。
- **Claude 规约**：本文档只是「索引 + 硬边界」摘要；细则在 `.claude/rules/`、`.claude/skills/`、`.claude/commands/`、`.claude/agents/`、`.claude/workflows/`、`.claude/hooks/`。