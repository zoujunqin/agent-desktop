# Agent Desktop — 阶段 A 实施计划：基建

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 从零搭建 agent-desktop 项目骨架，包括 pnpm + Vite 7 + React 19 + TypeScript 前端、Tauri 2 + Rust 后端、Biome + lefthook 工具链、shadcn/ui + Tailwind v4 + next-themes + i18n 基础。最终可演示：运行 `pnpm tauri dev` 启动一个带浅/深主题切换、中英文切换、shadcn 按钮组件的 Tauri 桌面窗口。

**Architecture:** 单仓（无 monorepo）。前端 React SPA + 文件路由；Tauri 2 做桌面壳。本阶段只搭骨架，不接业务逻辑、不接 Java 后端。Rust 端只做最小可启动窗口（不引入业务命令）。

**Tech Stack:** 见 spec §3。本阶段涉及：pnpm 9、Vite 7、React 19.1、TypeScript 5（strict）、TanStack Router、Tailwind CSS v4、shadcn/ui、next-themes、i18next、Biome 2、lefthook、Tauri 2、Rust stable。

**Spec:** `docs/superpowers/specs/2026-06-30-agent-desktop-design.md`

## Global Constraints

来自 spec，**本阶段所有任务都隐含遵守**：

- **Node**: ≥ 20.19 或 22.12
- **pnpm**: ≥ 9，通过 `corepack enable` 启用；在 `package.json` 用 `packageManager` 字段锁定
- **TypeScript**: `strict: true`、`noUncheckedIndexedAccess: true`、`exactOptionalPropertyTypes: true`
- **路径别名**: `@/*` → `src/*`
- **Tailwind**: v4，**不写** `tailwind.config.js`，配置在 CSS 的 `@theme` 块
- **Tauri**: 2.x，最新稳定
- **i18n**: zh-CN 主、en-US 次；UI 文案、注释、commit message 英文
- **目录**: 单仓 + features 切片（features 本阶段不涉及，但目录占位要建）
- **包管理**: pnpm；`.npmrc` 配 `node-linker=hoisted`
- **不写** monorepo 配置（spec §4）
- **不接** Java 后端（spec §1）
- **不接** 任何业务命令（spec §1）；Tauri capabilities 最小化

## 阶段 A 任务清单

- [ ] **Task A1: 项目初始化与版本基线**
- [ ] **Task A2: Vite + React + TypeScript 基础**
- [ ] **Task A3: Tauri 2 集成（最小可启动窗口）**
- [ ] **Task A4: 工具链（Biome + lefthook + commitlint）**
- [ ] **Task A5: Tailwind v4 + shadcn/ui**
- [ ] **Task A6: next-themes + i18n 基础**
- [ ] **Task A7: 阶段验收与 demo 验证**

---

## Task A1: 项目初始化与版本基线

**Files:**
- Create: `agent-desktop/.gitignore`
- Create: `agent-desktop/.npmrc`
- Create: `agent-desktop/package.json`
- Create: `agent-desktop/README.md`

**目标:** 建立仓库根的"项目元数据层"——git 忽略、pnpm 配置、package.json 基础、README。这是后续所有任务的基线。

### Step 1: 验证 Node 与启用 corepack

**Run:**
```bash
node --version
# 预期: v20.19+ 或 v22.12+

corepack enable
# 预期: 无输出（或 "Done."），corepack 启用
```

若 Node 版本不够，**停止**并提示用户升级；不要继续。

### Step 2: 创建 `.gitignore`

创建文件 `agent-desktop/.gitignore`：

```gitignore
# Dependencies
node_modules/
.pnpm-store/

# Build outputs
dist/
build/
out/
*.tsbuildinfo

# Vite
.vite/

# Tauri
src-tauri/target/
src-tauri/gen/
src-tauri/Cargo.lock

# Environment
.env
.env.local
.env.*.local

# Editor
.vscode/*
!.vscode/settings.json
!.vscode/extensions.json
.idea/
*.swp
*.swo
.DS_Store
Thumbs.db

# Logs
*.log
logs/

# Testing
coverage/
.nyc_output/
playwright-report/
test-results/

# OS
desktop.ini
```

### Step 3: 创建 `.npmrc`

创建文件 `agent-desktop/.npmrc`：

```ini
node-linker=hoisted
strict-peer-dependencies=false
auto-install-peers=true
shamefully-hoist=false
```

`node-linker=hoisted` 是 Tauri 开发模式需要——把 node_modules 提升到根目录，Rust 端能稳定找到。

### Step 4: 创建 `package.json`（基础版本）

创建文件 `agent-desktop/package.json`：

```json
{
  "name": "agent-desktop",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "packageManager": "pnpm@9.15.0",
  "engines": {
    "node": ">=20.19.0"
  },
  "scripts": {
    "dev": "vite",
    "build": "tsc -b && vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  }
}
```

**注意**: `"type": "module"` 让 `.js` 文件默认 ESM；所有配置（vite.config、tsconfig 的 `module`）用 ESM 风格。

### Step 5: 创建 README 占位

创建文件 `agent-desktop/README.md`：

```markdown
# Agent Desktop

A Tauri 2 + React 19 desktop client for the Agent platform.

## Status

Stage A: scaffolding only. See `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` for the design.

## Requirements

- Node >= 20.19
- pnpm >= 9 (via corepack)
- Rust stable (for Tauri)

## Development

```bash
corepack enable
pnpm install
pnpm tauri dev
```
```

### Step 6: 安装 pnpm 锁定版本

**Run:**
```bash
cd agent-desktop
corepack prepare pnpm@9.15.0 --activate
pnpm --version
# 预期: 9.15.0
```

### Step 7: 提交

**Run:**
```bash
git add .gitignore .npmrc package.json README.md
git commit -m "chore: initialize project metadata

- .gitignore for node/rust/editor artifacts
- .npmrc with node-linker=hoisted (Tauri dev requirement)
- package.json with pnpm@9.15.0 locked via packageManager
- Node engine pinned to >=20.19

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A2: Vite + React + TypeScript 基础

**Files:**
- Create: `agent-desktop/index.html`
- Create: `agent-desktop/vite.config.ts`
- Create: `agent-desktop/tsconfig.json`
- Create: `agent-desktop/tsconfig.app.json`
- Create: `agent-desktop/tsconfig.node.json`
- Create: `agent-desktop/src/main.tsx`
- Create: `agent-desktop/src/vite-env.d.ts`
- Modify: `agent-desktop/package.json`（添加依赖与 scripts）

**目标:** 让 `pnpm dev` 能跑一个最简 React 19 应用（Hello World），且 TypeScript strict 模式生效。

### Step 1: 安装 React + Vite 依赖

**Run:**
```bash
cd agent-desktop
pnpm add react@^19.1.0 react-dom@^19.1.0
pnpm add -D vite@^7.0.0 @vitejs/plugin-react@^4.3.0 typescript@^5.6.0 @types/react@^19.1.0 @types/react-dom@^19.1.0
```

**预期输出结尾**:
```
Done in XX.Xs
```

如果安装失败（如 pnpm 版本不对），检查 `packageManager` 字段。

### Step 2: 创建 `tsconfig.json`（根配置）

创建文件 `agent-desktop/tsconfig.json`：

```json
{
  "files": [],
  "references": [
    { "path": "./tsconfig.app.json" },
    { "path": "./tsconfig.node.json" }
  ]
}
```

### Step 3: 创建 `tsconfig.app.json`

创建文件 `agent-desktop/tsconfig.app.json`：

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "useDefineForClassFields": true,
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,

    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "moduleDetection": "force",
    "noEmit": true,
    "jsx": "react-jsx",

    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "noImplicitOverride": true,

    "baseUrl": ".",
    "paths": {
      "@/*": ["src/*"]
    }
  },
  "include": ["src"]
}
```

### Step 4: 创建 `tsconfig.node.json`

创建文件 `agent-desktop/tsconfig.node.json`：

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "lib": ["ES2023"],
    "module": "ESNext",
    "skipLibCheck": true,

    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "isolatedModules": true,
    "moduleDetection": "force",
    "noEmit": true,

    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true
  },
  "include": ["vite.config.ts"]
}
```

### Step 5: 创建 `vite.config.ts`

创建文件 `agent-desktop/vite.config.ts`：

```ts
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import path from 'node:path'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  server: {
    port: 1420,
    strictPort: true,
    // Tauri dev expects a fixed port
    host: false,
    hmr: {
      port: 1421,
    },
    watch: {
      // Tell vite to ignore watching `src-tauri`
      ignored: ['**/src-tauri/**'],
    },
  },
  clearScreen: false,
})
```

**重要**: 端口 1420 是 Tauri 约定（`tauri.conf.json` 里也要对齐），不要改。

### Step 6: 创建 `index.html`

创建文件 `agent-desktop/index.html`：

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/vite.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Agent Desktop</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

### Step 7: 创建 `src/vite-env.d.ts`

创建文件 `agent-desktop/src/vite-env.d.ts`：

```ts
/// <reference types="vite/client" />
```

### Step 8: 创建 `src/main.tsx`

创建文件 `agent-desktop/src/main.tsx`：

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

const rootEl = document.getElementById('root')
if (!rootEl) {
  throw new Error('Root element #root not found')
}

createRoot(rootEl).render(
  <StrictMode>
    <h1>Agent Desktop</h1>
    <p>Stage A scaffolding. See console for details.</p>
  </StrictMode>,
)
```

### Step 9: 验证 dev 启动

**Run:**
```bash
cd agent-desktop
pnpm dev
```

**预期**:
- 终端打印 `VITE v7.x.x  ready in XXX ms`
- `➜  Local:   http://localhost:1420/`
- 浏览器打开 `http://localhost:1420/` 显示 "Agent Desktop" 标题与提示文字
- **无 TypeScript 错误**（`noEmit` 模式下 build 才报，开发时 Vite 跳过）

按 `Ctrl+C` 停止 dev server。

### Step 10: 验证 TypeScript 严格模式

**Run:**
```bash
cd agent-desktop
pnpm exec tsc -b
```

**预期**:
- 无输出（exit code 0）
- 这证明 `tsconfig.app.json` 和 `tsconfig.node.json` 都通过严格模式编译

如果报错（如找不到 react 类型），回到 Step 1 检查 `@types/react`、`@types/react-dom` 是否装上。

### Step 11: 验证生产构建

**Run:**
```bash
cd agent-desktop
pnpm build
```

**预期**:
- 终端输出 `vite v7.x.x building for production...`
- 输出 `dist/` 目录
- 无错误

### Step 12: 提交

**Run:**
```bash
cd agent-desktop
git add index.html vite.config.ts tsconfig.json tsconfig.app.json tsconfig.node.json src/ package.json pnpm-lock.yaml
git commit -m "feat: add Vite 7 + React 19 + TypeScript strict

- Vite 7 with fixed port 1420 (Tauri convention)
- React 19.1 with react-jsx
- TypeScript strict + noUncheckedIndexedAccess + exactOptionalPropertyTypes
- Path alias @/* -> src/*

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A3: Tauri 2 集成（最小可启动窗口）

**Files:**
- Create: `agent-desktop/src-tauri/Cargo.toml`
- Create: `agent-desktop/src-tauri/build.rs`
- Create: `agent-desktop/src-tauri/tauri.conf.json`
- Create: `agent-desktop/src-tauri/src/main.rs`
- Create: `agent-desktop/src-tauri/src/lib.rs`
- Create: `agent-desktop/src-tauri/icons/`（图标文件）
- Create: `agent-desktop/src-tauri/capabilities/default.json`
- Modify: `agent-desktop/package.json`（加 `@tauri-apps/cli`、`@tauri-apps/api` 依赖）
- Modify: `agent-desktop/src/main.tsx`（用 Tauri API 检测运行时）

**目标:** 让 `pnpm tauri dev` 能起一个 Tauri 桌面窗口，加载 Vite 提供的 React 应用。本阶段 Rust 端只做最薄壳，不引入业务命令。

### Step 1: 安装 Tauri CLI 与 API

**Run:**
```bash
cd agent-desktop
pnpm add -D @tauri-apps/cli@^2.0.0
pnpm add @tauri-apps/api@^2.0.0
```

### Step 2: 安装 Rust 工具链（一次性）

**Run:**
```bash
# macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows: 下载 https://rustup.rs 的 rustup-init.exe 并运行

# 安装后确认
rustc --version
# 预期: rustc 1.xx.x (...)
cargo --version
```

若 Rust 未安装，**停止**并提示用户安装（rustup 官方安装脚本）。

### Step 3: 创建 `src-tauri/Cargo.toml`

创建文件 `agent-desktop/src-tauri/Cargo.toml`：

```toml
[package]
name = "agent-desktop"
version = "0.1.0"
description = "Agent Desktop - Tauri + React client"
authors = ["you"]
edition = "2021"
rust-version = "1.77"

[lib]
name = "agent_desktop_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

### Step 4: 创建 `src-tauri/build.rs`

创建文件 `agent-desktop/src-tauri/build.rs`：

```rust
fn main() {
    tauri_build::build()
}
```

### Step 5: 创建 `src-tauri/tauri.conf.json`

创建文件 `agent-desktop/src-tauri/tauri.conf.json`：

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Agent Desktop",
  "version": "0.1.0",
  "identifier": "com.agentdesktop.app",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "Agent Desktop",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600,
        "resizable": true,
        "fullscreen": false
      }
    ],
    "security": {
      "csp": "default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'"
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

### Step 6: 创建 `src-tauri/src/main.rs`

创建文件 `agent-desktop/src-tauri/src/main.rs`：

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    agent_desktop_lib::run()
}
```

### Step 7: 创建 `src-tauri/src/lib.rs`

创建文件 `agent-desktop/src-tauri/src/lib.rs`：

```rust
use tracing_subscriber::EnvFilter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging; respects RUST_LOG env var, defaults to "info"
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with_target(false)
        .init();

    tauri::Builder::default()
        .setup(|_app| {
            tracing::info!("Agent Desktop starting up");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Step 8: 创建 `src-tauri/capabilities/default.json`

创建文件 `agent-desktop/src-tauri/capabilities/default.json`：

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Default capabilities for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default"
  ]
}
```

### Step 9: 生成图标占位

Tauri 必须有图标才能 build。**最快的方式**是用 `tauri icon` 命令从一个源 PNG 生成全套。

**Step 9a**: 下载或创建一个 1024×1024 的 PNG 命名为 `app-icon.png`，放进 `src-tauri/icons/app-icon.png`。

**Step 9b**: 运行 `tauri icon` 生成全套：

**Run:**
```bash
cd agent-desktop
pnpm tauri icon src-tauri/icons/app-icon.png
```

**预期**:
- 在 `src-tauri/icons/` 下生成 `32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.icns`、`icon.ico` 等

若没有 1024×1024 的源 PNG，可以临时用一个简单的：把以下命令粘贴到任意终端（需要 `python` + `pillow`）：

```bash
python3 -c "
from PIL import Image
img = Image.new('RGBA', (1024, 1024), (60, 120, 240, 255))
img.save('src-tauri/icons/app-icon.png')
"
```

然后再 `pnpm tauri icon src-tauri/icons/app-icon.png`。

### Step 10: 更新 `src/main.tsx` 检测 Tauri 运行时

**Modify** `agent-desktop/src/main.tsx`：

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { isTauri } from '@tauri-apps/api/core'

const rootEl = document.getElementById('root')
if (!rootEl) {
  throw new Error('Root element #root not found')
}

function App() {
  return (
    <div>
      <h1>Agent Desktop</h1>
      <p>Stage A scaffolding.</p>
      <p>Runtime: {isTauri() ? 'Tauri' : 'Browser'}</p>
    </div>
  )
}

createRoot(rootEl).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
```

### Step 11: 启动 Tauri dev 模式

**Run:**
```bash
cd agent-desktop
pnpm tauri dev
```

**首次运行会**:
1. `pnpm dev` 启动 Vite（~1 秒）
2. `cargo build` 编译 Rust 端（首次 3-10 分钟，后续增量很快）
3. 弹出 Tauri 桌面窗口

**预期窗口内容**:
- 标题栏: "Agent Desktop"
- 页面: "Agent Desktop" 大标题、"Stage A scaffolding."、"Runtime: Tauri"

按 `Ctrl+C` 终止 dev 进程。

### Step 12: 验证生产构建

**Run:**
```bash
cd agent-desktop
pnpm tauri build
```

**预期**:
- 终端打印 `Finished ` 状态
- 产出 `src-tauri/target/release/bundle/` 下的安装包
  - macOS: `macos/Agent Desktop.app` 或 `dmg/`
  - Windows: `msi/` 或 `nsis/`

**注意**: 跨平台构建在 Windows 上只能打 Windows 安装包；在 macOS 上只能打 macOS 安装包。要在两种平台都发布，需要 CI matrix（Task 阶段 D 处理）。

### Step 13: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/ src/main.tsx package.json pnpm-lock.yaml
git commit -m "feat: integrate Tauri 2 with minimal Rust shell

- tauri 2 with tracing-subscriber logging
- tauri.conf.json with port 1420 alignment and strict CSP
- capabilities/default.json with core:default only
- main.tsx detects Tauri runtime
- pnpm tauri dev/build verified

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A4: 工具链（Biome + lefthook + commitlint）

**Files:**
- Create: `agent-desktop/biome.json`
- Create: `agent-desktop/lefthook.yml`
- Create: `agent-desktop/commitlint.config.cjs`
- Create: `agent-desktop/.editorconfig`
- Modify: `agent-desktop/package.json`（加 scripts）

**目标:** 把代码质量和提交规范工具链建好，让 `pnpm lint` / `pnpm format` / `git commit` 自动触发检查。

### Step 1: 安装 Biome

**Run:**
```bash
cd agent-desktop
pnpm add -D @biomejs/biome@^2.0.0
```

### Step 2: 初始化 Biome 配置

**Run:**
```bash
cd agent-desktop
pnpm exec biome init
# 提示: 创建 biome.json 与 .vscode/settings.json
# 选择 "No, I don't want to use VS Code settings" (之后我们手动)
```

**预期**: 创建了 `biome.json` 文件。

### Step 3: 替换为推荐配置

**Modify** `agent-desktop/biome.json`（完整内容替换）：

```json
{
  "$schema": "https://biomejs.dev/schemas/2.0.0/schema.json",
  "vcs": {
    "enabled": true,
    "clientKind": "git",
    "useIgnoreFile": true
  },
  "files": {
    "ignoreUnknown": false,
    "includes": [
      "**",
      "!**/dist",
      "!**/node_modules",
      "!**/src-tauri/target",
      "!**/src-tauri/gen",
      "!**/coverage",
      "!**/playwright-report",
      "!**/test-results"
    ]
  },
  "formatter": {
    "enabled": true,
    "indentStyle": "space",
    "indentWidth": 2,
    "lineWidth": 100,
    "lineEnding": "lf"
  },
  "linter": {
    "enabled": true,
    "rules": {
      "recommended": true,
      "suspicious": {
        "noExplicitAny": "warn"
      },
      "style": {
        "useImportType": "warn"
      }
    }
  },
  "javascript": {
    "formatter": {
      "quoteStyle": "double",
      "semicolons": "always",
      "trailingCommas": "all",
      "arrowParentheses": "always"
    }
  },
  "json": {
    "formatter": {
      "indentWidth": 2,
      "trailingCommas": "none"
    }
  },
  "assist": {
    "actions": {
      "source": {
        "organizeImports": "on"
      }
    }
  }
}
```

### Step 4: 安装 lefthook

**Run:**
```bash
cd agent-desktop
pnpm add -D lefthook@^1.10.0
```

### Step 5: 创建 `lefthook.yml`

创建文件 `agent-desktop/lefthook.yml`：

```yaml
pre-commit:
  parallel: true
  commands:
    biome-check:
      glob: "*.{js,ts,jsx,tsx,json,css}"
      run: pnpm exec biome check --write --no-errors-on-unmatched --files-ignore-unknown=true {staged_files}
      stage_fixed: true
    tsc-check:
      glob: "*.{ts,tsx}"
      run: pnpm exec tsc -b
      skip:
        - merge
        - rebase

pre-push:
  parallel: false
  commands:
    tsc-full:
      run: pnpm exec tsc -b --force
    biome-ci:
      run: pnpm exec biome ci
```

**说明**:
- `pre-commit`: 对暂存文件跑 Biome check + 自动修复，TS 类型检查（增量）
- `pre-push`: 跑完整 tsc + Biome ci（严格，不自动改）

### Step 6: 安装 commitlint 生态

**Run:**
```bash
cd agent-desktop
pnpm add -D @commitlint/cli@^19.0.0 @commitlint/config-conventional@^19.0.0
```

### Step 7: 创建 `commitlint.config.cjs`

创建文件 `agent-desktop/commitlint.config.cjs`：

```js
module.exports = {
  extends: ['@commitlint/config-conventional'],
}
```

### Step 8: 创建 `.editorconfig`

创建文件 `agent-desktop/.editorconfig`：

```ini
root = true

[*]
charset = utf-8
end_of_line = lf
indent_style = space
indent_size = 2
insert_final_newline = true
trim_trailing_whitespace = true

[*.md]
trim_trailing_whitespace = false

[*.{yml,yaml}]
indent_size = 2
```

### Step 9: 初始化 lefthook hooks

**Run:**
```bash
cd agent-desktop
pnpm exec lefthook install
```

**预期**: 输出 `git hook installed` 类似信息；`.git/hooks/pre-commit` 等被设置。

### Step 10: 完善 `package.json` scripts

**Modify** `agent-desktop/package.json`（替换 `scripts` 块）：

```json
{
  "scripts": {
    "dev": "vite",
    "build": "tsc -b && vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "lint": "biome check",
    "lint:fix": "biome check --write",
    "format": "biome format --write",
    "typecheck": "tsc -b",
    "prepare": "lefthook install"
  }
}
```

**说明**: `prepare` 会在 `pnpm install` 后自动跑 lefthook install——保证协作者 clone 后 hook 自动装上。

### Step 11: 验证 Biome

**Run:**
```bash
cd agent-desktop
pnpm lint
# 预期: 输出 "Checked N files in XXXms. No errors." 或仅 warning
pnpm format
# 预期: 自动格式化（如果有问题）
```

### Step 12: 验证 commitlint

**Run:**
```bash
cd agent-desktop
# 故意写一个不规范 message 测试
git commit --allow-empty -m "bad message"
# 预期: commitlint 拒绝，提示 type 必填
# 然后取消:
git reset --hard HEAD
```

**然后测试规范 message**:
```bash
git commit --allow-empty -m "chore: test commitlint"
# 预期: 通过
git reset --hard HEAD~1
```

### Step 13: 验证 pre-commit hook

**Run:**
```bash
cd agent-desktop
# 故意改一个文件
echo "// test" >> src/main.tsx
git add src/main.tsx
git commit -m "chore: test pre-commit hook"
# 预期: lefthook 跑 Biome check，可能修复格式问题
git reset --hard HEAD
# 恢复 src/main.tsx 到 HEAD
```

### Step 14: 提交

**Run:**
```bash
cd agent-desktop
git add biome.json lefthook.yml commitlint.config.cjs .editorconfig package.json pnpm-lock.yaml
git commit -m "chore: add Biome, lefthook, commitlint toolchain

- Biome 2 as unified lint+formatter (replaces ESLint+Prettier per design)
- lefthook pre-commit runs Biome on staged files; pre-push runs full tsc + biome ci
- commitlint enforces Conventional Commits
- prepare script auto-installs lefthook on pnpm install
- .editorconfig for cross-editor consistency

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A5: Tailwind v4 + shadcn/ui

**Files:**
- Create: `agent-desktop/src/styles/globals.css`
- Create: `agent-desktop/src/lib/utils.ts`
- Create: `agent-desktop/components.json`
- Create: `agent-desktop/src/components/ui/button.tsx`（shadcn add 生成）
- Create: `agent-desktop/src/components/ui/card.tsx`
- Modify: `agent-desktop/vite.config.ts`（加 Tailwind 插件）
- Modify: `agent-desktop/src/main.tsx`（import globals.css，演示 Button 与 Card）
- Modify: `agent-desktop/tsconfig.json`（paths 增补 `components`）

**目标:** Tailwind v4 通过 CSS-first 配置生效；shadcn/ui 初始化完成，演示 Button 与 Card 组件可正常渲染（验证 shadcn 与 Tailwind 集成正确）。

### Step 1: 安装 Tailwind v4 + Vite 插件

**Run:**
```bash
cd agent-desktop
pnpm add -D tailwindcss@^4.0.0 @tailwindcss/vite@^4.0.0
```

### Step 2: 修改 `vite.config.ts` 引入 Tailwind 插件

**Modify** `agent-desktop/vite.config.ts`（完整替换）：

```ts
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import path from 'node:path'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  server: {
    port: 1420,
    strictPort: true,
    host: false,
    hmr: {
      port: 1421,
    },
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  clearScreen: false,
})
```

### Step 3: 创建 `src/styles/globals.css`（Tailwind v4 入口）

创建文件 `agent-desktop/src/styles/globals.css`：

```css
@import "tailwindcss";

@theme {
  /* shadcn/ui 风格的 CSS 变量占位；后续 next-themes 任务会用 class 策略切换 */
  --color-background: oklch(1 0 0);
  --color-foreground: oklch(0.145 0 0);
  --color-card: oklch(1 0 0);
  --color-card-foreground: oklch(0.145 0 0);
  --color-primary: oklch(0.205 0 0);
  --color-primary-foreground: oklch(0.985 0 0);
  --color-muted: oklch(0.97 0 0);
  --color-muted-foreground: oklch(0.556 0 0);
  --color-border: oklch(0.922 0 0);
  --color-input: oklch(0.922 0 0);
  --color-ring: oklch(0.708 0 0);
  --radius: 0.5rem;
}

@layer base {
  * {
    border-color: var(--color-border);
  }
  body {
    background-color: var(--color-background);
    color: var(--color-foreground);
    font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  }
}
```

**说明**: v4 用 CSS 变量做主题。完整 shadcn 变量集后续在 next-themes 任务会替换。

### Step 4: 创建 `src/lib/utils.ts`（shadcn 工具函数）

创建文件 `agent-desktop/src/lib/utils.ts`：

```ts
import { clsx, type ClassValue } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
```

### Step 5: 安装 shadcn 依赖

**Run:**
```bash
cd agent-desktop
pnpm add class-variance-authority clsx tailwind-merge lucide-react
pnpm add -D @types/node
```

### Step 6: 初始化 shadcn/ui

**Run:**
```bash
cd agent-desktop
pnpm dlx shadcn@latest init -t vite
```

**交互回答**:
- TypeScript: yes
- Style: Default
- Base color: Slate
- Global CSS: `src/styles/globals.css`
- CSS variables for colors: yes
- Import alias for components: `@/components`
- Import alias for utils: `@/lib/utils`
- Write configuration to components.json: yes

**预期**:
- 创建 `components.json`
- 更新 `src/styles/globals.css`（替换 shadcn 风格变量）
- 提示 `components.json` 已创建

**重要**: shadcn 会改 `globals.css`——用 shadcn 生成的版本替换我们的占位（这是预期的）。

### Step 7: 添加 Button 与 Card 组件

**Run:**
```bash
cd agent-desktop
pnpm dlx shadcn@latest add button card
```

**预期**:
- 创建 `src/components/ui/button.tsx`
- 创建 `src/components/ui/card.tsx`
- 提示成功

### Step 8: 验证 `tsconfig.json` 的路径别名

`shadcn init` 可能修改了 `tsconfig.json` 的 `compilerOptions.paths`。**确认** `agent-desktop/tsconfig.json` 包含：

```json
{
  "compilerOptions": {
    "baseUrl": ".",
    "paths": {
      "@/*": ["./src/*"]
    }
  }
}
```

如果 `shadcn init` 没改好，手动补上。

### Step 9: 更新 `src/main.tsx` 演示 shadcn 组件

**Modify** `agent-desktop/src/main.tsx`（完整替换）：

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { isTauri } from '@tauri-apps/api/core'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import '@/styles/globals.css'

const rootEl = document.getElementById('root')
if (!rootEl) {
  throw new Error('Root element #root not found')
}

function App() {
  return (
    <div className="min-h-screen p-8 flex flex-col gap-6">
      <header>
        <h1 className="text-3xl font-bold">Agent Desktop</h1>
        <p className="text-muted-foreground">Stage A scaffolding.</p>
      </header>

      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>Runtime</CardTitle>
          <CardDescription>Where this UI is currently running.</CardDescription>
        </CardHeader>
        <CardContent>
          <p>Runtime: <strong>{isTauri() ? 'Tauri' : 'Browser'}</strong></p>
          <Button className="mt-4">shadcn Button works</Button>
        </CardContent>
      </Card>
    </div>
  )
}

createRoot(rootEl).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
```

### Step 10: 验证 dev 启动 + 组件渲染

**Run:**
```bash
cd agent-desktop
pnpm dev
```

**预期**:
- 浏览器打开 `http://localhost:1420/`（或 Tauri 窗口如果用 `pnpm tauri dev`）
- 看到 "Agent Desktop" 标题
- 看到一个 Card 包含 "Runtime: Tauri" 或 "Browser"
- Card 内有一个 "shadcn Button works" 按钮，点击有按下效果

按 `Ctrl+C` 停止。

### Step 11: 验证 TypeScript 严格模式

**Run:**
```bash
cd agent-desktop
pnpm typecheck
```

**预期**: 无错误（exit 0）。

如果 `Card` / `Button` 路径解析失败，检查 `tsconfig.json` 的 `paths` 是否有 `"@/*": ["./src/*"]`。

### Step 12: 验证 Biome 不报错

**Run:**
```bash
cd agent-desktop
pnpm lint
pnpm format
```

**预期**:
- `lint`: 无 error（warning 可接受）
- `format`: 自动修复格式

### Step 13: 提交

**Run:**
```bash
cd agent-desktop
git add src/ components.json package.json pnpm-lock.yaml vite.config.ts
git commit -m "feat: integrate Tailwind v4 + shadcn/ui

- Tailwind v4 via @tailwindcss/vite plugin (no tailwind.config.js)
- shadcn/ui initialized with Vite template, base color Slate
- Button and Card components added (copy-pasted, owned by repo)
- Path alias @/* configured in tsconfig
- App shows shadcn Card with Button to verify integration

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A6: next-themes + i18n 基础

**Files:**
- Create: `agent-desktop/src/i18n/index.ts`
- Create: `agent-desktop/src/i18n/types.ts`
- Create: `agent-desktop/src/i18n/locales/en/common.json`
- Create: `agent-desktop/src/i18n/locales/en/agents.json`
- Create: `agent-desktop/src/i18n/locales/zh-CN/common.json`
- Create: `agent-desktop/src/i18n/locales/zh-CN/agents.json`
- Create: `agent-desktop/src/components/theme-provider.tsx`
- Create: `agent-desktop/src/components/theme-toggle.tsx`
- Create: `agent-desktop/src/components/language-switcher.tsx`
- Modify: `agent-desktop/src/main.tsx`（wrap providers + 演示切换）
- Modify: `agent-desktop/src/styles/globals.css`（加 dark 变量）

**目标:** 主题（light/dark/system）和语言（zh-CN/en）可切换，UI 实时响应。本阶段 i18n 只覆盖 `common` + `agents` 两个 namespace 占位。

### Step 1: 安装 next-themes

**Run:**
```bash
cd agent-desktop
pnpm add next-themes@^0.4.0
```

### Step 2: 安装 i18next 生态

**Run:**
```bash
cd agent-desktop
pnpm add i18next@^23.0.0 react-i18next@^15.0.0 i18next-browser-languagedetector@^8.0.0
```

### Step 3: 更新 `globals.css` 加 dark 变量

**Modify** `agent-desktop/src/styles/globals.css`（在 shadcn 已有变量基础上，**确保**有 `:root.dark` 块；如果 shadcn 已有，跳过）。

shadcn 生成的 `globals.css` 通常已经包含 `.dark` 变量类。**手动检查并补全**——打开 `globals.css`，确认包含类似：

```css
.dark {
  --color-background: oklch(0.145 0 0);
  --color-foreground: oklch(0.985 0 0);
  /* ... 其他 dark 变量 ... */
}
```

如果没有，**在 `@layer base` 之前**手动加：

```css
.dark {
  --color-background: oklch(0.145 0 0);
  --color-foreground: oklch(0.985 0 0);
  --color-card: oklch(0.205 0 0);
  --color-card-foreground: oklch(0.985 0 0);
  --color-primary: oklch(0.922 0 0);
  --color-primary-foreground: oklch(0.205 0 0);
  --color-muted: oklch(0.269 0 0);
  --color-muted-foreground: oklch(0.708 0 0);
  --color-border: oklch(0.269 0 0);
  --color-input: oklch(0.269 0 0);
  --color-ring: oklch(0.439 0 0);
}
```

### Step 4: 创建 `src/components/theme-provider.tsx`

创建文件 `agent-desktop/src/components/theme-provider.tsx`：

```tsx
import { ThemeProvider as NextThemesProvider, type ThemeProviderProps } from 'next-themes'

export function ThemeProvider({ children, ...props }: ThemeProviderProps) {
  return <NextThemesProvider {...props}>{children}</NextThemesProvider>
}
```

### Step 5: 创建 `src/components/theme-toggle.tsx`

创建文件 `agent-desktop/src/components/theme-toggle.tsx`：

```tsx
import { useTheme } from 'next-themes'
import { Moon, Sun } from 'lucide-react'
import { Button } from '@/components/ui/button'

export function ThemeToggle() {
  const { theme, setTheme } = useTheme()
  const next = theme === 'dark' ? 'light' : 'dark'
  return (
    <Button
      variant="outline"
      size="icon"
      onClick={() => setTheme(next)}
      aria-label={`Switch to ${next} mode`}
    >
      <Sun className="h-4 w-4 dark:hidden" />
      <Moon className="h-4 w-4 hidden dark:block" />
    </Button>
  )
}
```

### Step 6: 创建 i18n 翻译文件

创建文件 `agent-desktop/src/i18n/locales/en/common.json`：

```json
{
  "appTitle": "Agent Desktop",
  "appSubtitle": "Stage A scaffolding.",
  "runtime": "Runtime",
  "themeToggle": "Toggle theme",
  "language": "Language"
}
```

创建文件 `agent-desktop/src/i18n/locales/en/agents.json`：

```json
{
  "title": "Agents",
  "list": "Agent list",
  "new": "New agent"
}
```

创建文件 `agent-desktop/src/i18n/locales/zh-CN/common.json`：

```json
{
  "appTitle": "智能体桌面",
  "appSubtitle": "阶段 A 脚手架。",
  "runtime": "运行时",
  "themeToggle": "切换主题",
  "language": "语言"
}
```

创建文件 `agent-desktop/src/i18n/locales/zh-CN/agents.json`：

```json
{
  "title": "智能体",
  "list": "智能体列表",
  "new": "新建智能体"
}
```

### Step 7: 创建 `src/i18n/types.ts`（类型增强）

创建文件 `agent-desktop/src/i18n/types.ts`：

```ts
import 'react-i18next'
import type en_common from './locales/en/common.json'
import type en_agents from './locales/en/agents.json'
import type zh_common from './locales/zh-CN/common.json'
import type zh_agents from './locales/zh-CN/agents.json'

const resources = {
  en: { common: en_common, agents: en_agents },
  'zh-CN': { common: zh_common, agents: zh_agents },
} as const

declare module 'react-i18next' {
  type DefaultResources = typeof resources
  // 让 t('common:appTitle') 有类型提示
  interface Resources extends DefaultResources {}
}
```

### Step 8: 创建 `src/i18n/index.ts`

创建文件 `agent-desktop/src/i18n/index.ts`：

```ts
import i18n from 'i18next'
import LanguageDetector from 'i18next-browser-languagedetector'
import { initReactI18next } from 'react-i18next'
import './types'

import en_common from './locales/en/common.json'
import en_agents from './locales/en/agents.json'
import zh_common from './locales/zh-CN/common.json'
import zh_agents from './locales/zh-CN/agents.json'

export const SUPPORTED_LANGUAGES = ['en', 'zh-CN'] as const
export type SupportedLanguage = (typeof SUPPORTED_LANGUAGES)[number]
export const DEFAULT_LANGUAGE: SupportedLanguage = 'zh-CN'

void i18n
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    resources: {
      en: { common: en_common, agents: en_agents },
      'zh-CN': { common: zh_common, agents: zh_agents },
    },
    fallbackLng: DEFAULT_LANGUAGE,
    supportedLngs: SUPPORTED_LANGUAGES as unknown as string[],
    defaultNS: 'common',
    ns: ['common', 'agents'],
    interpolation: {
      escapeValue: false, // React 已做 XSS 防护
    },
    detection: {
      order: ['localStorage', 'navigator'],
      caches: ['localStorage'],
      lookupLocalStorage: 'agent-desktop-lang',
    },
  })

export default i18n
```

### Step 9: 创建 `src/components/language-switcher.tsx`

创建文件 `agent-desktop/src/components/language-switcher.tsx`：

```tsx
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { SUPPORTED_LANGUAGES, type SupportedLanguage } from '@/i18n'

const LABELS: Record<SupportedLanguage, string> = {
  en: 'EN',
  'zh-CN': '中',
}

export function LanguageSwitcher() {
  const { i18n } = useTranslation()
  const current = i18n.language as SupportedLanguage
  const next: SupportedLanguage = current === 'zh-CN' ? 'en' : 'zh-CN'

  return (
    <Button
      variant="outline"
      size="sm"
      onClick={() => {
        void i18n.changeLanguage(next)
      }}
      aria-label="Switch language"
    >
      {LABELS[current]} → {LABELS[next]}
    </Button>
  )
}
```

### Step 10: 更新 `src/main.tsx` 集成所有 provider

**Modify** `agent-desktop/src/main.tsx`（完整替换）：

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { isTauri } from '@tauri-apps/api/core'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { ThemeProvider } from '@/components/theme-provider'
import { ThemeToggle } from '@/components/theme-toggle'
import { LanguageSwitcher } from '@/components/language-switcher'
import '@/i18n'
import '@/styles/globals.css'

const rootEl = document.getElementById('root')
if (!rootEl) {
  throw new Error('Root element #root not found')
}

function App() {
  const { t } = useTranslation()
  return (
    <div className="min-h-screen p-8 flex flex-col gap-6">
      <header className="flex items-start justify-between">
        <div>
          <h1 className="text-3xl font-bold">{t('appTitle')}</h1>
          <p className="text-muted-foreground">{t('appSubtitle')}</p>
        </div>
        <div className="flex gap-2">
          <LanguageSwitcher />
          <ThemeToggle />
        </div>
      </header>

      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>{t('runtime')}</CardTitle>
          <CardDescription>Where this UI is currently running.</CardDescription>
        </CardHeader>
        <CardContent>
          <p>{t('common:appTitle')} runtime: <strong>{isTauri() ? 'Tauri' : 'Browser'}</strong></p>
          <p className="mt-2">{t('agents:title')}: <Button variant="link">{t('agents:new')}</Button></p>
        </CardContent>
      </Card>
    </div>
  )
}

createRoot(rootEl).render(
  <StrictMode>
    <ThemeProvider attribute="class" defaultTheme="system" enableSystem>
      <App />
    </ThemeProvider>
  </StrictMode>,
)
```

### Step 11: 验证 dev 启动

**Run:**
```bash
cd agent-desktop
pnpm dev
```

**预期**:
- 浏览器（或 Tauri 窗口）打开
- 标题随语言切换：
  - 默认 zh-CN: "智能体桌面"
  - 切到 en: "Agent Desktop"
- 副标题同步切换
- 主题按钮：点击在 light/dark 间切换
- 系统默认主题跟随操作系统

按 `Ctrl+C` 停止。

### Step 12: 验证 TypeScript

**Run:**
```bash
cd agent-desktop
pnpm typecheck
```

**预期**: 无错误。

如果 `react-i18next` 的类型增强没生效（如 `t('appTitle')` 没补全），确认 `src/i18n/index.ts` 顶部有 `import './types'`，并且 `types.ts` 中 `interface Resources` 正确扩展。

### Step 13: 验证 Biome

**Run:**
```bash
cd agent-desktop
pnpm lint
pnpm format
```

### Step 14: 提交

**Run:**
```bash
cd agent-desktop
git add src/ package.json pnpm-lock.yaml
git commit -m "feat: add next-themes and i18n foundation

- next-themes with light/dark/system, persisted via class attribute
- i18next + react-i18next + browser-languagedetector
- zh-CN (default) and en, persisted in localStorage as 'agent-desktop-lang'
- TypeScript type augmentation for i18next Resources
- ThemeToggle and LanguageSwitcher components
- App demonstrates all i18n keys used in this stage

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task A7: 阶段验收与 demo 验证

**Files:**
- Modify: `agent-desktop/README.md`（更新状态说明）

**目标:** 走一遍完整流程，验证阶段 A 全部成果可重现；把验收步骤固化到 README。

### Step 1: 完整重装验证

**Run:**
```bash
cd agent-desktop
rm -rf node_modules dist src-tauri/target
pnpm install
# 预期: 装完无错误，pnpms 会触发 prepare 钩子重装 lefthook
```

### Step 2: 验证 lint + typecheck + build 全部通过

**Run:**
```bash
cd agent-desktop
pnpm lint
pnpm typecheck
pnpm build
```

**预期**:
- `lint`: 无 error
- `typecheck`: 无 error
- `build`: 产出 `dist/`，无 error

### Step 3: 验证 Tauri dev 启动

**Run:**
```bash
cd agent-desktop
pnpm tauri dev
```

**预期**:
- 1 秒内 Vite ready
- 5-15 秒（首次）Rust 编译完成
- 桌面窗口弹出，标题 "Agent Desktop"
- 窗口内可见：
  - 标题 "智能体桌面"（zh-CN 默认）
  - 右上角两个按钮：语言切换、主题切换
  - 一张 Card 显示 "运行时: Tauri" + "智能体: 新建智能体" 链接按钮
- 点击主题按钮：背景色在白/黑间切换
- 点击语言按钮：所有文案切到英文

按 `Ctrl+C` 停止 dev。

### Step 4: 验证 Tauri build 产出

**Run:**
```bash
cd agent-desktop
pnpm tauri build
```

**预期**:
- 终端 `Finished` 状态
- `src-tauri/target/release/bundle/` 下有安装包
  - Windows: `msi/*.msi` 或 `nsis/*.exe`
  - macOS: `dmg/*.dmg` 或 `macos/*.app`

### Step 5: 更新 README

**Modify** `agent-desktop/README.md`（完整替换）：

```markdown
# Agent Desktop

A Tauri 2 + React 19 desktop client for the Agent platform.

## Status

Stage A complete: scaffolding only (UI shell + toolchain, no business logic).

Implemented:
- Tauri 2 + Rust shell with strict CSP
- Vite 7 + React 19 + TypeScript strict
- shadcn/ui + Tailwind CSS v4 (CSS-first, no `tailwind.config.js`)
- next-themes (light/dark/system)
- i18next with zh-CN + en
- Biome 2 + lefthook + commitlint

Not yet implemented (later stages):
- Business APIs to Java backend
- Agent CRUD, chat streaming
- Auth, settings sync
- Auto-update, tray, global shortcuts
- Tests, CI

See `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` for the full design.

## Requirements

- Node >= 20.19
- pnpm >= 9 (via corepack)
- Rust stable (for Tauri)

## Development

```bash
corepack enable
pnpm install
pnpm tauri dev
```

Open the Tauri window. The UI shows the current runtime (Tauri or Browser) with theme and language switchers.

## Production Build

```bash
pnpm tauri build
# Output: src-tauri/target/release/bundle/
```

## Tooling

- `pnpm lint` — Biome check
- `pnpm format` — Biome format
- `pnpm typecheck` — TypeScript strict
- `pnpm tauri dev` — Run app with HMR
- `pnpm tauri build` — Production bundle
```

### Step 6: 提交

**Run:**
```bash
cd agent-desktop
git add README.md
git commit -m "docs: update README for Stage A completion

- Document implemented Stage A features
- Link to design spec
- Add dev/build commands

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

### Step 7: 阶段 A 收尾确认

**检查清单**（每条都必须 ✅）:

- [ ] `pnpm install` 无错误
- [ ] `pnpm lint` 无 error
- [ ] `pnpm typecheck` 无 error
- [ ] `pnpm build` 产出 `dist/`
- [ ] `pnpm tauri dev` 启动并显示 Tauri 窗口
- [ ] 主题按钮：light/dark 切换生效
- [ ] 语言按钮：zh-CN ↔ en 切换生效
- [ ] shadcn Button 与 Card 在 UI 中可见
- [ ] `pnpm tauri build` 产出安装包
- [ ] 所有改动已 commit，working tree 干净

**Run:**
```bash
cd agent-desktop
git status
# 预期: nothing to commit, working tree clean
```

**阶段 A 完成**。可以进入阶段 B（原生能力与 Rust 端 services）。

---

## Self-Review（plan 写完后自查）

### 1. Spec 覆盖

- §3.1 桌面壳 ✅ Task A3
- §3.2 前端 ✅ Task A2, A5, A6
- §3.3 Rust 后端（最小集） ✅ Task A3
- §3.4 工具链 ✅ Task A4
- §4 目录结构 ✅ 所有 task 都按 spec 目录建
- §10.1 Capabilities 最小化 ✅ Task A3 default.json 只有 `core:default`
- §10.2 CSP ✅ Task A3 tauri.conf.json 已设
- §12 开发体验 ✅ Task A2 vite HMR 端口、Task A3 tauri dev 命令

**不覆盖的 spec 项**（明确属后续阶段）:
- §3.3 全部 plugins（阶段 B）
- §3.3 keyring/reqwest/SSE crates（阶段 B）
- §5 状态管理（阶段 C）
- §6 核心交互流（阶段 C）
- §7 鉴权（阶段 C）
- §8 API 契约（阶段 C）
- §11 测试（阶段 D）
- §13 CI（阶段 D）

### 2. 占位符扫描

无 TBD/TODO/`类似 Task N`/空步骤。每步有具体代码或命令。

### 3. 类型一致性

- 路径别名 `@/*` 在 A2 定义、A5/A6 使用——一致
- i18n 类型增强在 A6 定义并立即使用——一致
- shadcn 路径 `@/components/ui/*` 在 A5/A6 复用——一致
- Tauri API 来自 `@tauri-apps/api/core` 的 `isTauri`——一致

### 4. 命令/路径一致性

- `pnpm tauri dev` 触发 `pnpm dev` 启动 Vite（1420）——一致（A2 vite.config + A3 tauri.conf `devUrl`）
- `pnpm tauri build` 触发 `pnpm build`——一致
- `prepare` script 在 install 时跑 `lefthook install`——A4 定义且 A5/A6 `pnpm install` 时自动触发
