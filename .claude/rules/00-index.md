---
description: 不可违反的项目军规索引 - 按编号查阅。每条 ≤ 30 行，含规则 / 触发场景 / 反例 / 自动检查
metadata:
  type: project
---

# 规则索引

本目录收录**不可违反的项目军规**。任何 LLM 行为、PR、commit 必须先过这些规则。
细则见各编号文件；架构总纲见 `docs/superpowers/specs/2026-06-30-agent-desktop-design.md`。

## 6 条军规

| # | 规则 | 一句话 | 自动检查 |
|---|---|---|---|
| 01 | [no-business-logic](01-no-business-logic.md) | 本仓不写业务逻辑；业务在 Java 后端 | brainstorming skill |
| 02 | [tokens-rust-only](02-tokens-rust-only.md) | access/refresh token 只在 Rust keyring | `block-token-leak.sh` |
| 03 | [ipc-architecture](03-ipc-architecture.md) | 所有后端调用走 api-client → tauri-bridge → commands | `block-direct-fetch.sh` + `pre-edit-ipc-shape.sh` |
| 04 | [stage-boundary](04-stage-boundary.md) | Stage A/B/C/D 不混做；stub 留给目标 stage | `stage-planner` agent |
| 05 | [secret-redaction](05-secret-redaction.md) | 日志含敏感字段必须过 `redact()` | `security-auditor` agent |
| 06 | [verification-required](06-verification-required.md) | 完成声明必须基于已执行命令输出 | `/verify` + Stop hook 提醒 |

## 如何使用

- **改代码前**：扫一眼相关规则（多数改动都会触发 03 + 06）
- **改架构前**：读 spec，再读 04（stage boundary）
- **加新规则**：编号递增 + 更新本索引 + 在 design spec 加引用

## 与其他层的关系

- **CLAUDE.md** 是「索引 + 硬边界」摘要
- **`.claude/skills/`** 是「触发式流程手册」（每条规则如何执行）
- **`.claude/agents/`** 是「专项审查员」（独立视角验证规则遵守）
- **`.claude/hooks/`** 是「自动门禁」（关键规则机器级强制）

**Why:** 大厂工程实践要求规则要「可被检索 + 可被强制 + 可被审计」三层。本目录提供第一层。
**How to apply:** 写代码前先 grep `.claude/rules/` 看相关条目；被任何 hook 阻断时查阅对应规则文件了解为什么。