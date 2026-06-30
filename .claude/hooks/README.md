# Agent Desktop — Claude Hooks

强执行层（deny-first）。所有脚本在命中规则时 `exit 2` 让 hook 阻断，不只是警告。

## Hook 清单

| # | 事件 | 文件 | 作用 |
|---|---|---|---|
| 1 | PreToolUse (Edit/Write) | `pre-edit-ipc-shape.sh` | 改 api-client.ts 时校验 args shape |
| 2 | PreToolUse (Edit/Write) | `pre-edit-capabilities.sh` | 改 capabilities 时校验 4 文件一致 |
| 3 | PreToolUse (Edit/Write) | `pre-edit-rust-secrets.sh` | 改 secrets.rs 时强制测试 |
| 4 | PreToolUse (Edit/Write) | `block-direct-fetch.sh` | 禁止前端 `fetch(http...)` |
| 5 | PreToolUse (Edit/Write) | `block-token-leak.sh` | 禁止 `access_token` 字面量入 src/ |
| 6 | PostToolUse (Edit) | `post-edit-router-gen.sh` | 改 routes 时自动 `pnpm router:gen` |
| 7 | PostToolUse (Edit) | `post-edit-cargo-check.sh` | 改 Rust 时后台 `cargo check` |
| 8 | Stop | `session-verify-reminder.sh` | session 收尾时提醒跑 `/verify` |

## 工作约定

### PreToolUse

- 输入：stdin 为 Claude 给的 JSON
- 取 `tool_input.file_path` 或 `tool_input.command`
- 命中规则 → `exit 2`，stderr 写原因
- 未命中 → `exit 0`，静默放行

### PostToolUse

- 输入同上
- 触发 `pnpm` 或 `cargo` 子进程
- 子进程失败可在 stderr 提示但不阻断后续 edit（Claude 可选择忽略）
- 用 `run_in_background: true` 异步跑更合适

### Stop

- 重新跑 `pnpm typecheck` / `cargo check` 一遍是否最近 5 分钟内跑过
- 若没跑过，stderr 输出建议跑 `/verify`

## 跨平台

所有脚本用 bash 语法（Git Bash on Windows + Linux + macOS 都覆盖）。路径用相对项目根目录。

## 调试

```bash
# 手工模拟 hook 输入
echo '{"tool_name":"Edit","tool_input":{"file_path":"src/lib/api-client.ts","new_string":"export const f = (x) => call(\"foo\", { req: x });","old_string":""}}' \
  | bash .claude/hooks/pre-edit-ipc-shape.sh
echo "exit=$?"
```

期望 `exit=0` 放行；改坏应该 `exit=2`。

## 与 rules / agents 的关系

| Layer | What it covers | When it fires |
|---|---|---|
| rules (.claude/rules/) | 不可违反的军规（语义描述） | 写代码前查表 |
| hooks (.claude/hooks/) | 关键的硬规则机器级强制 | 写代码时自动跑 |
| skills (.claude/skills/) | 触发式流程手册（含 when NOT + Pair with） | LLM 自主触发 |
| agents (.claude/agents/) | 独立视角审查 | 显式调用或 PR 前 |
| workflows (.claude/workflows/) | 复合流水线 | 显式调用或 Stage 切换 |

**Why:** hooks 是「不依赖 LLM 自觉」的最后防线。一旦 LLM 试图绕过，hook 立即阻断。
**How to apply:** 见 `settings.json` 的 hooks 配置块。