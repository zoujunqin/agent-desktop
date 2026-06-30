# Agent Desktop — 技术栈与架构设计

**日期**: 2026-06-30
**项目**: agent-desktop
**类型**: 桌面客户端

---

## 1. 项目定位与边界

Agent Desktop 是一个**纯客户端桌面应用**，用于智能体（Agent）的创建、管理和多模型对话。后端是**独立的 Java 项目**，不在本仓库内；本项目只负责桌面端 UI、原生系统集成、安全存储，以及作为与 Java 后端通信的本地网关层。

### 仓库内不包含
- 任何业务逻辑（智能体编排、知识库检索、模型调用等）
- 用户系统、会话持久化（除本地 IndexedDB 离线缓存）
- 后端 API 实现

### 仓库内包含
- Tauri + React 前端 UI
- Rust 端的窗口、原生桥接、安全存储、自动更新、托盘、快捷键
- Rust 端的 HTTP/SSE 代理（注入鉴权、统一错误、流式转发）
- 前端 zod schema（API 类型契约，由 Java 后端 OpenAPI 文档生成）

---

## 2. 用户场景

- 创建多个智能体并管理它们（CRUD）
- 与单个智能体进行多轮对话，支持流式响应和多模型
- 主题切换（暗/亮/系统，可扩展多套主题）
- 国际化（中/英）
- 自动更新
- 托盘 + 全局快捷键
- 安全存储登录凭证

---

## 3. 技术栈

### 3.1 桌面壳

| 项 | 版本 | 备注 |
|---|---|---|
| Tauri | 2.x（最新稳定） | 移动端能力预留，本期不发布 |
| Rust 工具链 | stable，edition 2021 | MSRV 由依赖决定 |
| Node | ≥ 20.19（或 22.12） | Vite 7 要求 |
| pnpm | ≥ 9.x（packageManager 字段锁定） | 通过 corepack 启用 |

### 3.2 前端

| 层 | 选型 | 备注 |
|---|---|---|
| 语言 | TypeScript 5.x（strict 模式） | `noUncheckedIndexedAccess`、`exactOptionalPropertyTypes` 开启 |
| 构建 | Vite 7.x | Vite 8 刚切 Rolldown，观望 |
| 框架 | React 19.1.x | 用 `use()`、`useOptimistic`、`useTransition` |
| 路由 | TanStack Router（file-based） | 类型安全 |
| 数据请求 | TanStack Query v5 | 与路由 loader 配合 |
| 状态管理 | Zustand 5 + Jotai 2 + TanStack Query | 见分工 |
| LLM 流式 | `@ai-sdk/react` 的 `useChat`，自定义 transport | 见 §6 |
| 表单 | react-hook-form 7 + zod 3 | 同一 schema 复用于 API 校验 |
| 样式 | Tailwind CSS v4 + `@tailwindcss/vite` | CSS-first 配置，无 `tailwind.config.js` |
| 组件 | shadcn/ui（按需 add） | 组件代码进项目自有目录 |
| 图标 | lucide-react | shadcn 默认 |
| 图表 | Recharts | 通用 dashboard |
| 虚拟列表 | `@tanstack/react-virtual` | 消息历史长列表 |
| Markdown | react-markdown + remark-gfm + rehype-raw | 智能体输出渲染 |
| 代码高亮 | shiki（构建时预渲染） | 不用 highlight.js |
| 主题 | next-themes | 暗/亮/系统，可扩展多套 |
| i18n | i18next 23 + react-i18next + i18next-browser-languagedetector | zh-CN 主，en-US 次 |
| 包管理 | pnpm | `.npmrc` 配 `node-linker=hoisted` |

### 3.3 Rust 后端

| 用途 | crate |
|---|---|
| 核心 | `tauri = "2"`、`tauri-build = "2"` |
| 自动更新 | `tauri-plugin-updater` |
| 开机启动 | `tauri-plugin-autostart` |
| 全局快捷键 | `tauri-plugin-global-shortcut` |
| 系统托盘 | `tauri-plugin-tray-icon` |
| 通知 | `tauri-plugin-notification` |
| 日志 | `tauri-plugin-log`（统一前后端日志） |
| 窗口状态 | `tauri-plugin-window-state` |
| OS 信息 | `tauri-plugin-os` |
| 系统浏览器 | `tauri-plugin-shell` |
| 安全凭证 | `keyring` crate（自封装，不用 Stronghold） |
| HTTP | `reqwest = { version = "0.12", features = ["stream", "json", "rustls-tls"] }` |
| SSE | `reqwest-eventsource`（基于 reqwest，含重连与心跳） |
| 序列化 | `serde` + `serde_json` |
| 错误 | `thiserror`（库内）+ `anyhow`（命令边界） |
| 日志 | `tracing` + `tracing-subscriber` |
| 时间 | `time`（避免 chrono 隐式本地化） |
| ID | `uuid`（v4） |
| 异步运行时 | tokio（Tauri 2 默认） |

### 3.4 工具链与代码质量

| 用途 | 选型 |
|---|---|
| Lint + Format | Biome 2.x（一统 ESLint + Prettier） |
| TypeScript 检查 | `tsc --noEmit`（CI 跑） |
| Git Hooks | lefthook（pre-commit Biome + tsc；pre-push 完整 tsc + vitest） |
| Commit 规范 | Conventional Commits + commitlint |
| 测试（前端） | Vitest 2.x + Testing Library + Playwright |
| 测试（Rust） | `cargo test`（单元 + 集成） |
| CI | GitHub Actions（quality + build matrix） |
| 依赖审计 | cargo-deny（禁用 GPL 系） |

---

## 4. 目录结构

单仓结构（**不用** monorepo，未来如需拆出 web 端可再迁移）：

```
agent-desktop/
├── src/                          # React 前端
│   ├── main.tsx
│   ├── routes/                   # TanStack Router file-based
│   │   ├── __root.tsx
│   │   ├── index.tsx
│   │   ├── agents/
│   │   │   ├── index.tsx
│   │   │   ├── $agentId.tsx
│   │   │   └── new.tsx
│   │   ├── chat/
│   │   │   └── $conversationId.tsx
│   │   ├── settings/
│   │   │   ├── index.tsx
│   │   │   ├── account.tsx
│   │   │   └── appearance.tsx
│   │   └── login.tsx
│   ├── features/                 # 业务切片
│   │   ├── agents/
│   │   ├── chat/
│   │   ├── settings/
│   │   └── auth/
│   ├── components/               # 通用 UI（业务无关）
│   │   └── ui/                   # shadcn 组件本地副本
│   ├── lib/
│   │   ├── tauri-bridge.ts       # invoke / Channel 封装
│   │   ├── api-client.ts         # 后端 API 调用包装
│   │   └── utils.ts
│   ├── stores/                   # Zustand 全局状态
│   ├── atoms/                    # Jotai 原子状态
│   ├── hooks/
│   ├── i18n/
│   │   ├── index.ts
│   │   ├── locales/
│   │   │   ├── en/
│   │   │   └── zh-CN/
│   │   └── types.ts              # i18next 类型增强
│   ├── styles/
│   │   ├── globals.css           # Tailwind v4 @import + @theme
│   │   ├── tokens.css
│   │   └── themes/
│   └── shared/                   # 跨层共享类型（zod schema）
│       ├── api/
│       │   ├── agents.ts
│       │   ├── chat.ts
│       │   └── auth.ts
│       └── events/               # SSE 事件 zod schema
├── src-tauri/                    # Rust 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── icons/
│   ├── capabilities/             # Tauri 2 权限清单
│   │   ├── default.json
│   │   ├── chat.json
│   │   └── settings.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── error.rs              # AppError + Serialize
│       ├── config.rs             # base URL、env 切换
│       ├── commands/
│       │   ├── mod.rs
│       │   ├── auth.rs
│       │   ├── agents.rs
│       │   ├── chat.rs           # chat_stream(Channel<StreamEvent>)
│       │   ├── settings.rs
│       │   └── system.rs
│       └── services/
│           ├── mod.rs
│           ├── http_client.rs    # Bearer 注入 + 401 自动刷新 + 重试
│           ├── sse_relay.rs      # 后端 SSE → Channel
│           ├── secrets.rs        # keyring 封装
│           └── tray.rs
├── scripts/
├── .vscode/
├── .github/workflows/
├── biome.json
├── tsconfig.json
├── vite.config.ts
├── package.json
├── pnpm-lock.yaml
├── README.md
└── docs/
    └── superpowers/
        └── specs/
            └── 2026-06-30-agent-desktop-design.md
```

### 目录原则

- **features 切片**：按业务垂直组织，每个 feature 自带 `components/`、`hooks/`、`types/`、`api/` 子目录
- **components/ui/** 只放跨 feature 复用的纯展示组件
- **shared/** 放跨前后端的 zod schema（Rust 端对应有 serde 类型）

---

## 5. 状态管理分工

| 库 | 职责 | 示例 |
|---|---|---|
| Zustand 5 | 全局 UI/会话状态，**不存业务数据** | 选中智能体 ID、侧边栏折叠、活动 tab、模态框栈 |
| Jotai 2 | 派生/原子状态、跨组件细粒度状态 | 聊天输入草稿、编辑表单临时状态、未保存指示 |
| TanStack Query | 服务端状态、缓存、失效 | 智能体列表、消息历史、用户设置 |
| Tauri commands | 触发副作用的唯一入口 | 写操作、自动刷新 |

**规则**：业务数据绝不进 Zustand/Jotai，统一走 Query。

---

## 6. 核心交互流

### 6.1 聊天流式（SSE 经由 Rust）

```
┌──────────────┐         invoke             ┌──────────────────┐
│  React UI    │ ───────────────────────►  │  Rust Backend    │
│  (useChat)  │ ◄───── Channel<Event> ─── │                  │
└──────────────┘                           └────────┬─────────┘
                                                    │ HTTPS + SSE
                                                    ▼
                                          ┌──────────────────┐
                                          │  Java Backend    │
                                          └──────────────────┘
```

**步骤**：

1. 用户在 `features/chat` 输入消息，触发 `useChat.handleSubmit`
2. 自定义 `transport` 调用 `invoke('chat_stream', { channel, agentId, messages })`
3. Rust 端 `chat_stream` 命令：
   - 从 keyring 读 access_token（过期则自动用 refresh_token 刷新）
   - 创建 `Channel<StreamEvent>`（Tauri 2 `tauri::ipc::Channel`）
   - `tokio::spawn` 任务：`reqwest_eventsource` 流式打 Java 后端 `POST /chat/{agentId}/stream`
   - 每个 SSE event → 转换为 `UIMessageStreamPart` 枚举 → `channel.send(...)`
4. 前端 `useChat` 的 transport 把 `Channel` 数据桥接回 AI SDK 内部 reducer
5. UI 自动重渲染（React 19 自动批处理）

**Rust 端 SSE 事件结构**（与 AI SDK 对齐）：

```rust
#[derive(Serialize, Clone)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum StreamEvent {
    #[serde(rename = "text-delta")]
    TextDelta { delta: String },
    #[serde(rename = "reasoning-delta")]
    ReasoningDelta { delta: String },
    #[serde(rename = "tool-call")]
    ToolCall { id: String, name: String, args: serde_json::Value },
    #[serde(rename = "tool-result")]
    ToolResult { id: String, result: serde_json::Value },
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(rename = "finish")]
    Finish { reason: String },
}
```

如果 Java 后端 SSE 格式与 AI SDK 不一致，Rust 端做一层映射转换。

### 6.2 自动登录态恢复

```
app 启动
  → main.rs 调用 secrets::load_tokens()
    → keyring 取 access_token
      → 有：调 /me 验证；失败则尝试 refresh
      → 无：跳登录页
```

### 6.3 Token 自动刷新

Rust 端 `http_client` 是有状态中间件：

```
业务请求
  → http_client.send(req)
    → 注入 Authorization: Bearer <access_token>
    → 收到 401
      → 调 POST /auth/refresh（带 refresh_token）
        → 成功：写回 keyring，重试原请求
        → 失败：清理 keyring，前端跳登录
```

前端**不感知**刷新过程。

---

## 7. 鉴权与后端集成

### 7.1 登录方式

账号密码 + JWT。**不**走系统浏览器跳转 OAuth。

- 登录：`POST /auth/login`，body `{ username, password }`，响应 `{ access_token, refresh_token, user }`
- 刷新：`POST /auth/refresh`，body `{ refresh_token }`
- 当前用户：`GET /me`

### 7.2 Token 存储

- access_token / refresh_token 存 keyring（macOS Keychain / Windows Credential Manager）
- 前端**永远不接触**明文 token
- 所有出站 HTTP 由 Rust 端注入 `Authorization: Bearer ...` 头

### 7.3 用户偏好同步

主题、语言、智能体默认排序等偏好**后端同步为主**：

- `GET /settings` 拉取完整偏好
- `PUT /settings` 全量覆盖（patch 用 `PATCH /settings`）
- 应用启动时先读 localStorage 兜底（避免白屏），再异步拉云端覆盖
- 本地 IndexedDB 缓存只用于离线查看最近消息（最近 N 条，不做主数据）

### 7.4 环境切换

dev / staging / prod 三套后端 URL，存 `tauri.conf.json` 的 `app.config` 字段，启动时由 Rust 端读入 `config.rs`：

```rust
pub struct AppConfig {
    pub api_base_url: String,
    pub env: Environment, // Dev / Staging / Prod
}
```

dev 模式默认 Dev，prod 模式默认 Prod；用户在设置页可手动切换并热生效（无需重启）。

---

## 8. API 契约

### 8.1 类型生成流水线

Java 后端提供 **OpenAPI 3 / Swagger JSON** 文档，作为前后端类型对齐的真相源。

```
Java 后端 OpenAPI JSON
  ↓ openapi-typescript
.d.ts 类型
  ↓ openapi-zod-client
zod schema
  ↓ src/shared/api/*.ts
前端使用
```

Rust 端对应类型**手写 serde 结构**（不强求自动生成，但保持与 OpenAPI schema 同步）。如未来需要自动化，可用 `progenitor` 或 `oapi-codegen` 的 Rust 端口。

### 8.2 已知 API 列表

| 方法 | 路径 | 用途 |
|---|---|---|
| POST | `/auth/login` | 登录 |
| POST | `/auth/refresh` | 刷新 token |
| POST | `/auth/logout` | 登出 |
| GET | `/me` | 当前用户 |
| GET | `/agents` | 智能体列表（分页） |
| POST | `/agents` | 创建智能体 |
| GET | `/agents/{id}` | 智能体详情 |
| PATCH | `/agents/{id}` | 更新智能体 |
| DELETE | `/agents/{id}` | 删除智能体 |
| POST | `/chat/{agentId}/stream` | 流式对话（SSE） |
| GET | `/conversations` | 会话列表 |
| GET | `/conversations/{id}/messages` | 消息历史（分页） |
| GET | `/settings` | 拉取偏好 |
| PUT | `/settings` | 全量保存偏好 |
| PATCH | `/settings` | 增量保存偏好 |

具体字段在 OpenAPI 文档落地后填入 zod schema。

### 8.3 智能体实体（参考形态）

```typescript
const AgentSchema = z.object({
  id: z.string().uuid(),
  name: z.string().min(1).max(50),
  description: z.string().max(500),
  avatar: z.string().url().optional(),
  systemPrompt: z.string().min(1),
  model: z.object({
    provider: z.enum(['openai', 'claude', 'deepseek', 'ollama']),
    modelId: z.string(),
    temperature: z.number().min(0).max(2).default(0.7),
    maxTokens: z.number().int().positive().optional(),
  }),
  tools: z.array(z.object({
    id: z.string(),
    name: z.string(),
    config: z.record(z.unknown()),
  })),
  knowledge: z.array(z.object({
    id: z.string(),
    name: z.string(),
  })),
  tags: z.array(z.string()),
  enabled: z.boolean().default(true),
  createdAt: z.string().datetime(),
  updatedAt: z.string().datetime(),
});
```

（最终字段以 Java 后端 OpenAPI 为准。）

---

## 9. 错误处理

### 9.1 Rust 端

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("auth failed: {0}")]
    Auth(String),
    #[error("stream interrupted")]
    StreamInterrupted,
    #[error("settings: {0}")]
    Settings(String),
    #[error("internal: {0}")]
    Internal(#[from] anyhow::Error),
}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = std::result::Result<T, AppError>;
```

所有 command 返回 `Result<T, AppError>`。

### 9.2 前端

- `tauri-bridge.ts` 统一封装 invoke，成功返回 `T`，失败抛 `TauriError`
- React 错误边界兜底：每个路由一个 `ErrorBoundary`，全局一个 catch-all
- 表单错误用 `zod` 校验（不依赖后端返回）
- 网络错误统一展示 toast（sonner）

---

## 10. 安全策略

### 10.1 Tauri Capabilities（最小权限）

`src-tauri/capabilities/` 按功能拆分：

- `default.json`：基础窗口、网络、对话框
- `chat.json`：chat 功能需要的细粒度权限
- `settings.json`：设置相关

**禁止**：
- `shell:allow-execute`（不执行任意命令）
- 全局 `fs:allow-read`（按需 scope 路径）
- 前端 `http` 权限（所有出站 HTTP 必须经 Rust）

### 10.2 CSP

```json
"security": {
  "csp": "default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'"
}
```

### 10.3 依赖审计

- `cargo-deny`：禁用 GPL 系依赖；license 白名单；漏洞告警
- GitHub Dependabot 自动 PR
- CI 跑 `cargo deny check`

### 10.4 敏感数据

- Token 永远只在 Rust 端 + keyring
- 日志文件脱敏：tracing 字段值含 `password`/`token` 时自动 mask
- 自动更新校验签名：`tauri-plugin-updater` 配公钥

---

## 11. 测试策略

| 层 | 工具 | 覆盖目标 | 速度目标 |
|---|---|---|---|
| Rust 单元 | `cargo test` | services/, error, sse 解析 | < 1s |
| Rust 集成 | `tests/` | commands 端到端（含 mock 后端） | < 10s |
| 前端单元 | Vitest | hooks, atoms, 工具函数 | < 5s |
| 前端组件 | Vitest + Testing Library | 关键组件（智能体卡、聊天输入、设置面板） | < 10s |
| E2E | Playwright + tauri-driver | 启动 → 登录 → 创建智能体 → 聊天 → 关闭 | < 60s |

**启动阶段先写的关键测试**：
- Rust `sse_relay.rs`：用 mockito 模拟 SSE，验证事件转发
- Rust `http_client.rs`：401 触发自动刷新，重试成功
- Rust `secrets.rs`：keyring mock 测存取
- 前端 `useChat`：自定义 transport 接 mock Channel
- 前端 i18n：所有 namespace 翻译完整性（CI 跑 `i18next-parser`）
- Playwright：基本启动 + 登录 + 创建智能体

**不写**：
- UI 截图回归（成本太高）
- 性能测试（等真有性能问题再做）

---

## 12. 开发体验

- `pnpm tauri dev`：一条命令起 Vite + Tauri + HMR
- 前端代码改动 HMR 热更新；Rust 改动重启窗口
- 内置 DevTools：`Ctrl+Shift+I`（macOS `Cmd+Option+I`）
- VS Code 推荐扩展：Biome、Tailwind IntelliSense、rust-analyzer、Tauri
- 提供 `.vscode/settings.json`（不强制）

---

## 13. CI

GitHub Actions 工作流：

1. **quality** job：
   - `pnpm install --frozen-lockfile`
   - `pnpm biome ci`
   - `pnpm tsc --noEmit`
   - `pnpm vitest run --coverage`
   - `cargo fmt --check`
   - `cargo clippy -- -D warnings`
   - `cargo test`
   - `cargo deny check`

2. **build** job（依赖 quality，matrix: windows-latest, macos-latest）：
   - `pnpm tauri build`

3. **release** job（手动触发 + tag 推送）：
   - `pnpm tauri build` 产出安装包
   - 发 GitHub Release
   - 更新 updater JSON 端点

---

## 14. 后续工作（不在本 spec 范围）

- 工作流画布（如果后期要做节点编排）
- 本地 LLM 推理（Ollama 适配）
- 移动端（Tauri 2 已支持，但本期不发布）
- 多端 SDK 抽取（如需 monorepo 拆分）

---

## 15. 风险与决策记录

| 决策 | 原因 |
|---|---|
| 不上 monorepo | 单仓够用，未来需要再迁 |
| 不用 Stronghold 用 keyring | Stronghold 配置复杂，keyring 已够用 |
| Vite 7 不用 8 | Vite 8 刚换 Rolldown，生态跟进中 |
| TanStack Router 不用 React Router | 类型安全更好，适合中后台+多模块 |
| Vercel AI SDK 保留 useChat | 流式 + 工具调用 UI 都有，只换 transport |
| SSE 经 Rust 端 | 鉴权统一、流量可控、错误统一处理 |
| 不带本地数据库 | 偏好云同步为主，缓存前端 IndexedDB |
| 不接 Sentry 等 APM | YAGNI；日志先够用 |
| Biome 替代 ESLint+Prettier | 一体化、配置少、速度快 |