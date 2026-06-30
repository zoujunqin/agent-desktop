---
description: 规则 04 - Stage A/B/C/D 不混做；stub 留给目标 stage
metadata:
  type: project
---

# 04-stage-boundary

## 规则

项目分四个阶段交付，**禁止跨阶段混入**：

| Stage | 范围 | 当前状态 |
|---|---|---|
| **A** | 最小 Tauri + React 壳（Vite + 路由 + i18n + 主题） | ✅ done |
| **B** | 原生能力 + Rust services + IPC bridge（9 plugins + 14 commands + /health） | ✅ done |
| **C** | 业务 API 接 Java 后端、agent CRUD、chat 流式 UI、auth UI、settings 同步 | ⏳ next |
| **D** | 替换 updater 公钥、Vitest + Playwright、CI、cargo-deny | ⏳ future |

每个 stage 自己的 plan 文件：`docs/superpowers/plans/2026-06-30-agent-desktop-stage-{a,b,c,d}.md`

## 触发场景

- 在 Stage B 阶段尝试写 chat 流式 UI
- 在 Stage C 阶段提前加 Vitest 配置
- 在 Stage D 之前替换 updater pubkey 占位符
- 把 `Err(AppError::Internal("X: Stage C"))` 替换为真实实现，但当前还在 Stage B

## 反例

```rust
// ❌ 在 Stage B 阶段（Java 后端未就绪）就把 list_agents 写为真实实现
#[tauri::command]
pub async fn list_agents(state: State<'_, AppStateInner>) -> AppResult<Vec<Agent>> {
    // 假设 Java 后端 /api/agents 已存在
    let url = state.config_state.active_base_url()?.join("/api/agents")?;
    let resp = state.http.execute(Method::GET, url, None).await?;
    // ... 灾难：Java 后端还没写，前端先 mock 出数据
}
```

```ts
// ❌ 在 Stage C 阶段提前加 Stage D 的 Vitest
// src/lib/api-client.test.ts
import { listAgents } from "./api-client";
// Vitest 还没装就跑测试
```

## 正例

```rust
// ✅ Stage B 边界 - stub
#[tauri::command]
pub async fn list_agents(state: State<'_, AppStateInner>) -> AppResult<Vec<Agent>> {
    // Stage B: stub. Stage C will replace with real implementation
    Err(crate::AppError::Internal("list_agents: Stage C".to_string()))
}
```

```rust
// ✅ Stage C - 替换 stub 为真实实现
#[tauri::command]
pub async fn list_agents(state: State<'_, AppStateInner>) -> AppResult<Vec<Agent>> {
    let url = state.config_state.active_base_url()?.join("/api/agents")
        .map_err(|e| AppError::Config(e.to_string()))?;
    let resp = state.http.execute(Method::GET, url, None).await?;
    if !resp.status().is_success() {
        return Err(AppError::Network(format!("list_agents: HTTP {}", resp.status())));
    }
    Ok(resp.json().await.map_err(|e| AppError::Network(e.to_string()))?)
}
```

## 如何判断「现在在哪个 stage」

1. 看 `CLAUDE.md` §9（Stage 进度）
2. 看 `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` §「当前里程碑」
3. 看 git log 的最近 commit message（应在 Stage X 收尾）
4. 跑 `/stage-plan` 询问（最权威）

## Stub 协议

每个 stub 必须包含：

- `AppError::Internal` 或 `AppError::Auth`
- 消息含目标 stage 标识（如 `"list_agents: Stage C"`）
- 在 `docs/superpowers/specs/` 留下 hook 注释：「Stage C will replace」

## 跨 stage 的硬约束

- Stage A 的代码不允许 Stage C 改动（除非 B 改动衍生）
- Stage D 的代码不允许 C 提前合入
- 任何「顺手优化」如果落在错误 stage，写到目标 stage 的 plan 里，下一阶段做

## 自动检查

- **强制层**：无（语义判断）
- **拦截层**：`/stage-plan` 命令 + `stage-planner` agent
- **兜底层**：用户每阶段开始时确认

**Why:** 阶段化交付防止「Stage B+½」式的偷偷蔓延——半成品硬化为技术债。
**How to apply:** 看到 stub 时不要急着替换；看到真实现时确认是否在目标 stage。