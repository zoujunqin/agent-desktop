---
description: 规则 01 - 本仓不写业务逻辑；业务在 Java 后端
metadata:
  type: project
---

# 01-no-business-logic

## 规则

agent-desktop 是**纯客户端**。本仓不写：

- Agent 编排（ReAct、Plan-and-Execute、Tool Router）
- 知识库检索（向量召回、BM25、rerank）
- 模型调用（LLM API、Prompt 构造、token 计数）
- 会话持久化（除本地 IndexedDB 离线缓存）

所有业务逻辑在**独立的 Java 项目**（仓库外）。

## 触发场景

任何提案包含以下关键词时立即停手：

- "调用 LLM / 调模型 / 调 OpenAI / 调 Claude"
- "知识库 / RAG / 向量检索 / embedding"
- "会话历史持久化到服务端"
- "新建 agent 类型 / 自定义 tool"

## 反例

```ts
// ❌ src/features/chat/useChat.ts
const response = await fetch("https://api.openai.com/v1/chat/completions", {
  method: "POST",
  headers: { Authorization: `Bearer ${apiKey}` },  // 灾难
  body: JSON.stringify({ model: "gpt-4", messages }),
});
```

```rust
// ❌ src-tauri/src/commands/agents.rs
fn execute_agent_logic(agent: Agent, prompt: String) -> Result<String> {
    // 自己实现 ReAct loop、调用模型、解析工具调用
}
```

## 正例

```ts
// ✅ src/features/chat/useChat.ts - 仅 UI + transport
const { messages, sendMessage } = useChat({
  transport: new TauriChannelTransport(chatStream),
});
```

```rust
// ✅ src-tauri/src/commands/chat.rs - 代理
#[tauri::command]
pub async fn chat_stream(req: ChatStreamRequest, channel: Channel<StreamEvent>) -> AppResult<()> {
    relay_sse(&state, req, channel).await
}
```

## 自动检查

- **强制层**：无（语义层面无法 grep）
- **拦截层**：`superpowers:brainstorming` skill + 用户确认
- **兜底层**：用户提问「这是 Java 后端任务，还是仅限桌面端的桥接任务？」

## 例外

- 前端**展示**业务结果（渲染 agent 列表、显示消息）合法
- 前端**轻量本地缓存**（IndexedDB 存最近 N 条消息）合法
- Rust 端**网络代理**（HttpClient、SSE relay）合法

## 违反时的后果

如果实现已经写完才发现是 Java 后端任务：

1. 删除实现 → 改为 IPC stub（返回 `AppError::Internal("X: pending Java endpoint")`）
2. 在 `.claude/rules/01-no-business-logic.md` 加反例条目
3. 通知用户：此功能属 Java 后端，需另起 PR

**Why:** 业务逻辑一旦在本仓实现，后续 Java 后端需要对齐两端 schema，重复劳动。
**How to apply:** 任何「让 AI 写一段调用模型的代码」的请求——先停，问「这是 Java 后端任务吗？」。