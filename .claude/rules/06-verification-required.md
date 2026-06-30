---
description: 规则 06 - 完成声明必须基于已执行命令输出
metadata:
  type: project
---

# 06-verification-required

## 规则

**任何「完成 / 修好 / 可提 PR / works」声明，必须基于实际执行的验证命令输出。**

不许写：

- "改完了，应该可以了。"
- "类型应该对。"
- "我读了代码觉得没问题。"

必须含：

- 跑了哪些命令
- 每条命令的 exit code
- 输出摘要（贴 1-3 行关键输出）

## 触发场景

- 用户问「做完了吗 / 可以 PR 吗 / 能不能合并」
- LLM 自行总结阶段任务
- Stop hook 触发（自动提醒未跑 `/verify`）

## 反例

```
> 修好了，可以提 PR。
```

```
> list_agents 已经接到 Java 后端了。
```

```
> 我读了 http_client.rs，逻辑是对的。
```

## 正例

```
> list_agents 已接入 Java 后端（mock 端点）。
>
> 验证：
> - `pnpm typecheck` — exit 0，无错误
> - `pnpm lint` — exit 0，0 errors / 2 warns（pre-existing）
> - `cargo check --manifest-path src-tauri/Cargo.toml` — 编译通过，0 warnings
> - `pnpm tauri dev`（手动）— 窗口打开，/health 显示 `appVersion: 0.1.0`
>
> 文件：src-tauri/src/commands/agents.rs:18、src/lib/api-client.ts:24
>
> 遗留：Java 后端真实 /api/agents 端点尚未实现；当前用 mock-server 验证。
```

## 最小验证集

按改动范围选其中匹配项：

| 改动 | 必跑 |
|---|---|
| 任意 TS/TSX | `pnpm typecheck` |
| 任意 TS/TSX | `pnpm lint` |
| 新增/删除 routes/ | `pnpm router:gen` |
| 任意 Rust | `cargo check --manifest-path src-tauri/Cargo.toml` |
| 改了 errors / config / secrets / sse | `cargo test --manifest-path src-tauri/Cargo.toml --lib` |
| 改了 9 个 plugin 任一 | `cargo build --manifest-path src-tauri/Cargo.toml` |
| 用户可见改动 | `pnpm tauri dev` 手动测 |

## 自动化门禁

- **`/verify` 命令**：一键跑 `pnpm typecheck` + `pnpm lint` + `cargo check`，可加 `--with-tests` / `--boot`
- **`session-verify-reminder.sh`**（Stop hook）：session 结束时若没跑过 `/verify` 提醒一次
- **`post-edit-cargo-check.sh`**（PostToolUse）：改 Rust 时后台跑 `cargo check`，失败时阻断后续 edit

## 命令输出必须粘贴

不要说「我跑了 typecheck 通过了」，贴：

```bash
$ pnpm typecheck
> tsc -b
# (no output)
$ echo $?
0
```

或者直接 `/verify` 的 markdown 表：

```
| Command                                          | Exit | Notes |
|--------------------------------------------------|------|-------|
| pnpm typecheck                                   | 0    | clean |
| pnpm lint                                        | 0    | 0 e / 2 w |
| cargo check --manifest-path src-tauri/Cargo.toml | 0    | clean |
```

**Why:** TypeScript strict + Rust borrow checker 都不会放过半成品。「应该没问题」是 LLM 最常见的伪完成。
**How to apply:** 把 `/verify` 跑出来的输出直接粘到完成消息里——不是描述它，是粘贴它。