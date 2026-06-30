---
description: 规则 03 - 所有后端调用走 api-client → tauri-bridge → commands 五层通路
metadata:
  type: project
---

# 03-ipc-architecture

## 规则

**唯一通路**（自上而下）：

```
React 组件
  → src/lib/api-client.ts 的导出函数
  → src/lib/tauri-bridge.ts 的 call<T>()
  → tauri invoke(cmd, args)
  → src-tauri/src/commands/*.rs 的 #[tauri::command]
  → src-tauri/src/services/* (http_client / sse_relay / secrets)
  → 远程 Java 后端
```

**禁止**：

- 前端直接 `fetch()` 后端 API（违反 CSP、绕开鉴权注入）
- 前端直接 `import { invoke } from "@tauri-apps/api/core"`（必须经 `call<T>()` 统一错误类型化为 `TauriError`）
- 新增 `#[tauri::command]` 而不导出对应的 api-client 函数

## 触发场景

- 新增任何调用后端的代码
- 新增 `#[tauri::command]`
- 修改 `src/lib/api-client.ts` / `src/lib/tauri-bridge.ts`
- 修改 `src-tauri/src/commands/*.rs` 注册项

## 反例

```ts
// ❌ src/features/agents/list.ts
import { useEffect } from "react";

export function useAgents() {
  useEffect(() => {
    fetch("http://localhost:8080/api/agents", {
      headers: { Authorization: `Bearer ${getToken()}` },  // 灾难
    });
  }, []);
}
```

```ts
// ❌ src/features/agents/list.ts - 绕过 call<T>()
import { invoke } from "@tauri-apps/api/core";
const result = await invoke("list_agents");  // 错误未类型化
```

```rust
// ❌ src-tauri/src/commands/auth.rs - 新增命令但未注册
#[tauri::command]
pub async fn refresh_token(...) -> AppResult<...> {  // 编译通过但不工作
    // ...
}

// commands/mod.rs 的 generate_handler! 未添加
```

## 正例

```ts
// ✅ src/lib/api-client.ts
export const listAgents = (): Promise<Agent[]> =>
  call<Agent[]>("list_agents");
```

```ts
// ✅ src/features/agents/useAgents.ts
const { data } = useQuery({
  queryKey: ["agents"],
  queryFn: listAgents,
});
```

```rust
// ✅ src-tauri/src/commands/agents.rs
#[tauri::command]
pub async fn list_agents(state: State<'_, AppStateInner>) -> AppResult<Vec<Agent>> {
    let url = state.config_state.active_base_url()?
        .join("/api/agents")
        .map_err(|e| AppError::Config(e.to_string()))?;
    let resp = state.http.execute(Method::GET, url, None).await?;
    Ok(resp.json().await.map_err(|e| AppError::Network(e.to_string()))?)
}
```

## 自动检查

- **强制层**：
  - `block-direct-fetch.sh` PreToolUse：拦截 `src/**` 内 `fetch(` / `new EventSource(` / `XMLHttpRequest(` 直接调用
  - `pre-edit-ipc-shape.sh` PreToolUse：编辑 `src/lib/api-client.ts` 时校验 args shape
- **审查层**：`ts-reviewer` agent（专门看跨层类型契约）
- **手动校验**：每加一个 `#[tauri::command]` 必查 `commands/mod.rs` 的 `generate_handler!`

## 命令名约定

- Rust 命令：**snake_case**（如 `list_agents`）
- TS 导出：**camelCase**（如 `listAgents`）
- args shape：若 Rust 期望 `req: MyRequest`，前端必须传 `{ req: {...} }`

## CSP 配合

`tauri.conf.json` 的 CSP 锁 `default-src 'self'`，所以即使有人绕过 `call<T>()`，`fetch(http://...)` 也会被 WebView 拦截。但**不要依赖 CSP 兜底**——它是深度防御，不是主防线。

## 违反时的后果

- 跳过 `call<T>()`：错误类型丢失，前端无法按 `kind` 分类用户提示
- 跳过 `api-client.ts`：散落的 invoke 调用难以审计
- 跳过 command 注册：静默失败，前端收到 `NoSuchCommand` 但没线索

**Why:** 这条通路是经过设计的鉴权注入点（Bear token 在 Rust 端附加）和统一错误模型（`AppError → TauriError`）的唯一生效位置。
**How to apply:** 写新后端调用代码前先在 `src/lib/api-client.ts` 加导出，再写 React 调用。