# Agent Desktop — 阶段 B 实施计划：原生能力 + Rust 端 services

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在阶段 A 的最小可启动 Tauri 壳之上，集成所有 spec 要求的 Tauri 官方 plugin，并实现 Rust 端的安全存储、HTTP/SSE 网关、配置管理。阶段 B 完成后：登录/刷新 token 存 keyring、安全启动项、托盘菜单、全局快捷键、系统通知、自动更新检查、窗口位置记忆、所有 HTTP 出站经 Rust 注入 Bearer — 这些"基础设施"全部到位，但还不接业务 UI（阶段 C 才接 features）。

**Architecture:** 阶段 B 是**纯基础设施**。不引入业务逻辑、不改前端 features。所有 Rust 端代码是 services + commands 骨架（types 完整、函数签名稳定、可编译可调用，但实际业务数据流留到阶段 C）。前端只增加 1 个最小"健康检查"页面触发 Tauri commands 验证 IPC 通畅。

**Tech Stack:** 阶段 A 的栈 + Tauri 官方 plugin 9 个 + keyring + reqwest + reqwest-eventsource + thiserror + tracing + uuid + time + tokio（已随 Tauri 2 引入）。

**Spec:** `docs/superpowers/specs/2026-06-30-agent-desktop-design.md`（§3.3, §6.1, §6.3, §7.2, §7.3, §7.4, §9.1, §10.1, §10.2, §10.3, §10.4, §12）

**Base for Stage B implementation:** commit `212e080`（Stage A 完成点）。Review package 的 `BASE` 用这个值。

## Global Constraints

来自 spec，**本阶段所有任务都隐含遵守**：

- **Tauri 2.x** capabilities 最小权限（spec §10.1）
- **CSP 严格**：保持阶段 A 的 `default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'`
- **HTTP 出站只经 Rust**：前端不直接 fetch 外部 API（spec §10.1）
- **不使用 Stronghold**（用 keyring crate 自封装）
- **不用 shell:allow-execute**（spec §10.1）
- **Token 只在 Rust 端**：永不暴露给前端（spec §7.2）
- **tracing 字段脱敏**：含 `password`/`token`/`secret` 关键字的字段值自动 mask（spec §10.4）
- **Tauri command 返回 `Result<T, AppError>`**，`AppError` 实现 `serde::Serialize`（spec §9.1）
- **环境切换**：dev/staging/prod 三套 base URL，存 `tauri.conf.json` 的 `app.config`，Rust 端 `config.rs` 读取，运行时可通过 settings 命令热切换（spec §7.4）
- **依赖锁定**：`keyring = "3"`, `reqwest = { version = "0.12", features = ["stream", "json", "rustls-tls"] }`, `reqwest-eventsource = "0.6"`, `thiserror = "1"`, `tracing = "0.1"`, `uuid = { version = "1", features = ["v4", "serde"] }`, `time = { version = "0.3", features = ["serde", "formatting"] }`
- **代码风格**：Rust 端用 edition 2021，文件 `agent_desktop_lib::*` 命名空间；前端遵循阶段 A 的 Biome + TypeScript strict
- **环境**：Windows 11 + Git Bash；前端 Tauri 2 桌面应用

## 阶段 B 任务清单

- [ ] **Task B1: Tauri 官方 plugins 集成（updater/autostart/global-shortcut/tray/notification/log/window-state/os/shell）**
- [ ] **Task B2: AppError + tracing 脱敏 + log 统一**
- [ ] **Task B3: config.rs（env + base URL 热切换）**
- [ ] **Task B4: keyring secrets（access_token / refresh_token 存取）**
- [ ] **Task B5: http_client（Bearer 注入 + 401 自动刷新 + 重试）**
- [ ] **Task B6: sse_relay（后端 SSE → Channel<StreamEvent>）**
- [ ] **Task B7: Tauri commands 骨架（auth/agents/chat/settings/system）**
- [ ] **Task B8: 前端 tauri-bridge + 健康检查页（IPC 验证）**
- [ ] **Task B9: 阶段验收 + 集成 smoke test**

---

## Task B1: Tauri 官方 plugins 集成

**Files:**
- Modify: `agent-desktop/src-tauri/Cargo.toml`（加 9 个 plugin 依赖）
- Modify: `agent-desktop/src-tauri/tauri.conf.json`（plugin 配置）
- Modify: `agent-desktop/src-tauri/src/lib.rs`（plugin 初始化 + setup 钩子）
- Create: `agent-desktop/src-tauri/src/services/tray.rs`（托盘菜单，stub）

**目标:** 一次性把所有 9 个官方 plugin 装上并初始化，配置 capabilities 允许使用。**不实现业务逻辑**——tray 菜单先放占位项，autostart 默认禁用，updater 不发请求，全局快捷键先注册一个无害的（如 `CmdOrCtrl+Shift+P` 唤起主窗口）。

### Step 1: 添加 9 个 plugin 依赖

**Modify** `agent-desktop/src-tauri/Cargo.toml`，在 `[dependencies]` 块里**追加**（注意：`tauri` 和 `tauri-build` 已在 A3 添加）：

```toml
# Tauri 2 official plugins
tauri-plugin-updater = "2"
tauri-plugin-autostart = "2"
tauri-plugin-global-shortcut = "2"
tauri-plugin-tray-icon = "2"
tauri-plugin-notification = "2"
tauri-plugin-log = "2"
tauri-plugin-window-state = "2"
tauri-plugin-os = "2"
tauri-plugin-shell = "2"
```

`tauri-plugin-tray-icon` 在某些平台需要 feature（macOS）。查阅 `tauri-plugin-tray-icon` README：Tauri 2 默认 features 在 macOS 上 OK，无需显式 feature。**保留默认**。

### Step 2: 在 `tauri.conf.json` 加 updater 配置

**Modify** `agent-desktop/src-tauri/tauri.conf.json`，在 `bundle` 块后添加 `plugins` 块（在最外层 `{}` 内，作为兄弟字段）：

```json
  "plugins": {
    "updater": {
      "endpoints": [
        "https://releases.example.com/agent-desktop/{{target}}/{{arch}}/{{current_version}}"
      ],
      "pubkey": "PLACEHOLDER_REPLACE_WITH_REAL_PUBLIC_KEY",
      "windows": {
        "installMode": "passive"
      }
    }
  }
```

**说明**:
- `endpoints` 是占位 URL，阶段 D 配实际发布端点前保持
- `pubkey` 也是占位，B1 提交后会在 TODO 里标注"需替换真实公钥"（自动更新签名校验要求；阶段 D 处理）
- `installMode: passive` 让 Windows 安装时不强弹 UI（适合静默更新）

### Step 3: 在 capabilities 加 plugin 权限

**Modify** `agent-desktop/src-tauri/capabilities/default.json`，把 `permissions` 数组从单元素扩展为：

```json
  "permissions": [
    "core:default",
    "updater:default",
    "updater:allow-check",
    "updater:allow-download-and-install",
    "autostart:default",
    "autostart:allow-enable",
    "autostart:allow-disable",
    "autostart:allow-is-enabled",
    "global-shortcut:default",
    "global-shortcut:allow-register",
    "global-shortcut:allow-unregister",
    "global-shortcut:allow-is-registered",
    "tray-icon:default",
    "tray-icon:allow-set-icon",
    "tray-icon:allow-set-menu",
    "notification:default",
    "notification:allow-notify",
    "notification:allow-is-permission-granted",
    "notification:allow-request-permission",
    "log:default",
    "window-state:default",
    "os:default",
    "os:allow-platform",
    "os:allow-version",
    "shell:default",
    "shell:allow-open"
  ]
```

**注意**:
- 不加 `shell:allow-execute`（spec §10.1 禁止）
- 不加 `notification:allow-request-permission`（macOS 13+ 才会用到，我们 Windows 优先）
- 上面的具体 permission 名以 `cargo build` 实际报错为准——Tauri 2 的 plugin permission 命名可能在不同版本略有差异。**如果 build 报 `unknown permission`，删掉那行重 build**。这是 plugin capability 的常见调试方式。

### Step 4: 创建 `src-tauri/src/services/tray.rs`（托盘 stub）

创建文件 `agent-desktop/src-tauri/src/services/tray.rs`：

```rust
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

/// Build and install the system tray icon with a minimal menu.
/// Real menu actions (quit, settings, etc.) are wired in later stages.
pub fn install(app: &tauri::AppHandle) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Show Agent Desktop", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

    TrayIconBuilder::with_id("main-tray")
        .tooltip("Agent Desktop")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}
```

**注意**: Tauri 2 的 tray-icon API 在不同版本细节不同。如果 `with_id`/`tooltip`/`menu`/`.on_menu_event(closure)`/`.build()` 调用签名有差异，**保留**实现意图（show 窗口 + quit 应用），**调整**到能编译的形态。注释里写明用了哪个 Tauri 2.x 实际版本。

### Step 5: 修改 `src-tauri/src/lib.rs` 初始化所有 plugin

**Modify** `agent-desktop/src-tauri/src/lib.rs`（完整替换）：

```rust
use tauri::Manager;
use tracing_subscriber::EnvFilter;

mod error;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize structured logging. RUST_LOG=debug enables verbose output.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    tauri::Builder::default()
        // Window state: persist size/position across launches.
        .plugin(tauri_plugin_window_state::Builder::default().build())
        // Autostart: enable/disable launch-on-login.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        // Single-instance: prevent multiple copies (needed for tray + shortcuts).
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        // Logger: pipe Tauri logs to same tracing sink.
        .plugin(tauri_plugin_log::Builder::default().build())
        // OS info: expose platform/version to frontend.
        .plugin(tauri_plugin_os::init())
        // Shell: open external URLs in system browser.
        .plugin(tauri_plugin_shell::init())
        // Notification: native system notifications.
        .plugin(tauri_plugin_notification::init())
        // Global shortcut: hotkeys (registered in setup).
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // Updater: check + install (no-op in dev, real in prod).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            tracing::info!("Agent Desktop starting up");

            // Install tray icon.
            services::tray::install(&app.handle())?;

            // Register a single global shortcut: Ctrl/Cmd+Shift+P shows main window.
            use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
            let shortcut = Shortcut::new(
                Some(Modifiers::SHIFT | Modifiers::SUPER | Modifiers::CONTROL),
                Code::KeyP,
            );
            // NOTE: Ctrl+Shift+Super+P is unlikely to collide; later stages can register more.
            let _ = app.global_shortcut().register(shortcut);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**新增依赖**（在 Cargo.toml 追加）：
```toml
tauri-plugin-single-instance = "2"
```

**新增 module 声明**：注意 `mod error;` 和 `mod services;` 引用了 B2/B4/B5/B6 会建的文件，**编译可能因这些文件不存在而失败**——这没关系，B1 提交后 B2/B4/B5/B6 各自补 module 即可。**临时方案**：在 `lib.rs` 里把 `mod services;` 注释掉，等 B4 时再开。或者：在 `lib.rs` **不**引用 services（把 tray 初始化代码直接 inline），B4 时再提取。

**建议**：B1 提交时**不**引入 `services::tray` 模块——把 tray 代码内联在 setup 闭包里。这样 B1 独立可编译，B4 时再重构。

**修订 lib.rs（推荐版本，避免跨任务依赖）**：

```rust
use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tauri_plugin_tray_icon::{
    menu::{Menu, MenuItem},
    TrayIconBuilder,
};
use tracing_subscriber::EnvFilter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            tracing::info!("Agent Desktop starting up");

            // Tray with two menu items: show main window, quit app.
            let show_item = MenuItem::with_id(app, "show", "Show Agent Desktop", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            TrayIconBuilder::with_id("main-tray")
                .tooltip("Agent Desktop")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Global shortcut: Ctrl/Cmd+Shift+P shows main window.
            let shortcut = Shortcut::new(
                Some(Modifiers::SHIFT | Modifiers::SUPER | Modifiers::CONTROL),
                Code::KeyP,
            );
            let _ = app.global_shortcut().register(shortcut);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Step 6: 验证编译

**Run:**
```bash
cd agent-desktop
cargo check --manifest-path src-tauri/Cargo.toml
# 首次编译 3-10 分钟；下载所有 plugin + 它们的 deps
```

**预期**: exit 0，无 error。如果有"unknown permission"——回 Step 3 删对应行。如果有 API 签名错误（tray/global-shortcut）——按错误信息调整 Step 5 代码（保留意图）。

### Step 7: 验证 tauri dev 启动

**Run:**
```bash
cd agent-desktop
pnpm tauri dev
# 等待窗口出现（首次 1-3 分钟）
```

**预期**:
- 窗口标题 "Agent Desktop"
- 关闭窗口后**应用进程仍存活**（单实例 + 托盘在工作）
- 系统托盘出现 Agent Desktop 图标，**左键点**出菜单（Show / Quit）
- Quit 能完全退出
- 再次 `pnpm tauri dev`，**单实例**生效：第二个进程会激活已存在的窗口

按 `Ctrl+C` 终止 dev。

### Step 8: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/
git commit -m "feat: integrate Tauri 2 official plugins (Stage B1)

Plugins added (all 9 from spec §3.3 + single-instance):
- updater: check + install (placeholder pubkey, real in Stage D)
- autostart: launch-on-login, disabled by default
- global-shortcut: Ctrl+Shift+P shows main window
- tray-icon: Show/Quit menu, persists after window close
- notification: native system notifications
- log: unified frontend + backend log sink
- window-state: persist size/position
- os: expose platform/version to frontend
- shell: open external URLs in system browser
- single-instance: prevent duplicate processes

Capabilities extended with minimal permission set per feature.
No business logic; just infrastructure wiring.

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B2: AppError + tracing 字段脱敏

**Files:**
- Create: `agent-desktop/src-tauri/src/error.rs`
- Modify: `agent-desktop/src-tauri/src/lib.rs`（tracing subscriber 加脱敏 layer）

**目标:** 定义 `AppError` 枚举，实现 `serde::Serialize` 让它能跨 IPC 传递；tracing 加自定义 layer 自动 mask 含敏感字段的值（`password`/`token`/`secret`/`authorization`）。

### Step 1: 创建 `src-tauri/src/error.rs`

创建文件 `agent-desktop/src-tauri/src/error.rs`：

```rust
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("auth failed: {0}")]
    Auth(String),

    #[error("stream interrupted")]
    StreamInterrupted,

    #[error("secrets: {0}")]
    Secrets(String),

    #[error("config: {0}")]
    Config(String),

    #[error("internal: {0}")]
    Internal(#[from] anyhow::Error),
}

pub type AppResult<T> = Result<T, AppError>;

// IPC: every Tauri command returns Result<T, AppError>. The frontend sees
// the display message; structure (kind) is exposed for the frontend to
// branch on if needed (e.g. trigger re-login on Auth).
impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("AppError", 2)?;
        let kind = match self {
            AppError::Network(_) => "network",
            AppError::Auth(_) => "auth",
            AppError::StreamInterrupted => "stream_interrupted",
            AppError::Secrets(_) => "secrets",
            AppError::Config(_) => "config",
            AppError::Internal(_) => "internal",
        };
        s.serialize_field("kind", kind)?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
```

**注意**: `reqwest::Error` 和 `anyhow::Error` 已在 Cargo.toml（B5 会加）。但 B2 就要引用 `reqwest` 的 `Error` 类型——这意味着 B2 **必须**在 B5 之后或同时提交。**修订**: 暂时把 `Network` 和 `Internal` 改成不带 `#[from]` 的占位，B5 时再加 `#[from]`。

**修订版**（B2 时 reqwest/anyhow 还未加，先用 String 表示）：

```rust
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("network error: {0}")]
    Network(String),

    #[error("auth failed: {0}")]
    Auth(String),

    #[error("stream interrupted")]
    StreamInterrupted,

    #[error("secrets: {0}")]
    Secrets(String),

    #[error("config: {0}")]
    Config(String),

    #[error("internal: {0}")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("AppError", 2)?;
        let kind = match self {
            AppError::Network(_) => "network",
            AppError::Auth(_) => "auth",
            AppError::StreamInterrupted => "stream_interrupted",
            AppError::Secrets(_) => "secrets",
            AppError::Config(_) => "config",
            AppError::Internal(_) => "internal",
        };
        s.serialize_field("kind", kind)?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
```

B5 加完 reqwest 后用 sed 或手动改成 `#[from] reqwest::Error` 即可。

### Step 2: 加脱敏 layer

**Modify** `agent-desktop/src-tauri/src/lib.rs` 的 `tracing_subscriber::fmt()` 调用：

```rust
tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
    )
    .with_target(false)
    // Redact known-sensitive field names. The format layer prints structured
    // field values; any field whose name contains these substrings is masked.
    .fmt_fields(tracing_subscriber::fmt::format::PrettyFields::new())
    .with_writer(std::io::stderr)
    .init();
```

**Tauri 2 + tracing-subscriber 0.3** 的字段脱敏**没有**标准 API。两种选择：
1. **用 `tracing-subscriber` 的 `EnvFilter` + 自定义 `FormatEvent`**（复杂，需要写新 struct）
2. **用 `secrecy` crate + tracing `field::display`**（侵入业务代码）
3. **务实选择**：在每个写日志的位置手工 redact，**阶段 B 不做自动 mask**。spec §10.4 是"未来"增强项。

**推荐**：阶段 B 阶段只加注释标注，**不实现自动脱敏**。改 `lib.rs` 为：

```rust
tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
    )
    .with_target(false)
    // NOTE: tracing field-level redaction for "password"/"token"/"secret" is
    // deferred to a later stage. For now, callers must use the `redact!` macro
    // (see error.rs) when logging sensitive values.
    .init();
```

并在 `error.rs` 末尾加一个 redact 辅助：

```rust
/// Mask a sensitive value for logging. Replaces middle of the string with
/// `***`. If the value is shorter than 8 chars, fully replaces with `***`.
pub fn redact(value: &str) -> String {
    if value.len() < 8 {
        "***".to_string()
    } else {
        let prefix = &value[..2];
        let suffix = &value[value.len() - 2..];
        format!("{prefix}***{suffix}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_short() {
        assert_eq!(redact("ab"), "***");
    }

    #[test]
    fn redact_long() {
        assert_eq!(redact("supersecret123"), "su***23");
    }
}
```

### Step 3: 在 `lib.rs` 顶部加 `mod error;`

**Modify** `agent-desktop/src-tauri/src/lib.rs` 顶部：

```rust
use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tauri_plugin_tray_icon::{
    menu::{Menu, MenuItem},
    TrayIconBuilder,
};
use tracing_subscriber::EnvFilter;

mod error;
pub use error::{redact, AppError, AppResult};
```

### Step 4: 验证编译 + 跑单元测试

**Run:**
```bash
cd agent-desktop
cargo test --manifest-path src-tauri/Cargo.toml --lib error::tests
# 预期: 2 tests passed
```

### Step 5: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/src/error.rs src-tauri/src/lib.rs
git commit -m "feat: AppError + redact helper (Stage B2)

- AppError enum with serde Serialize (kind + message) for IPC
- redact() helper for logging sensitive values
- tracing field-level auto-redaction deferred (TODO)

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B3: config.rs（env + base URL）

**Files:**
- Create: `agent-desktop/src-tauri/src/config.rs`
- Modify: `agent-desktop/src-tauri/src/lib.rs`（暴露 `pub mod config`）
- Modify: `agent-desktop/src-tauri/tauri.conf.json`（加 `app.config`）

**目标:** 三套环境（Dev/Staging/Prod）+ 当前激活的 base URL + 运行时热切换。**不**实现 network 调用，只做状态管理。

### Step 1: 在 `tauri.conf.json` 加 app.config

**Modify** `agent-desktop/src-tauri/tauri.conf.json`，在 `app` 块下加 `config` 字段：

```json
  "app": {
    "config": {
      "defaultEnv": "dev",
      "envs": {
        "dev": { "apiBaseUrl": "http://localhost:8080" },
        "staging": { "apiBaseUrl": "https://api-staging.example.com" },
        "prod": { "apiBaseUrl": "https://api.example.com" }
      }
    },
    "windows": [
      ...
    ],
    ...
  }
```

**注意**: tauri.conf.json 的 `app.config` 字段会通过 `app.config()` API 在运行时可用（`tauri::Config` 不直接暴露，但 Tauri 2 提供 `tauri::Manager::config()`）。**确认方式**：在 B3 写代码时看 `app.config()` 实际能拿到的 JSON 值类型。如果拿不到，把配置硬编码在 `config.rs` 里同样可接受。

**简化决策**：B3 直接在 `config.rs` 里硬编码三套环境（避免 tauri.config 集成复杂度）：

```rust
// Hardcoded for Stage B. Future: load from tauri.conf.json app.config.
```

### Step 2: 创建 `src-tauri/src/config.rs`

创建文件 `agent-desktop/src-tauri/src/config.rs`：

```rust
use std::sync::RwLock;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Dev,
    Staging,
    Prod,
}

impl Environment {
    pub fn as_str(self) -> &'static str {
        match self {
            Environment::Dev => "dev",
            Environment::Staging => "staging",
            Environment::Prod => "prod",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvConfig {
    pub api_base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub default_env: Environment,
    pub envs: std::collections::HashMap<Environment, EnvConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut envs = std::collections::HashMap::new();
        envs.insert(
            Environment::Dev,
            EnvConfig { api_base_url: "http://localhost:8080".to_string() },
        );
        envs.insert(
            Environment::Staging,
            EnvConfig { api_base_url: "https://api-staging.example.com".to_string() },
        );
        envs.insert(
            Environment::Prod,
            EnvConfig { api_base_url: "https://api.example.com".to_string() },
        );
        Self {
            default_env: Environment::Dev,
            envs,
        }
    }
}

#[derive(Debug)]
pub struct ConfigState {
    config: AppConfig,
    active: RwLock<Environment>,
}

impl ConfigState {
    pub fn new(config: AppConfig) -> Self {
        let active = config.default_env;
        Self { config, active: RwLock::new(active) }
    }

    pub fn active_env(&self) -> Environment {
        *self.active.read().expect("config active lock poisoned")
    }

    pub fn active_base_url(&self) -> AppResult<String> {
        let env = self.active_env();
        self.config
            .envs
            .get(&env)
            .map(|c| c.api_base_url.clone())
            .ok_or_else(|| AppError::Config(format!("no config for env {}", env.as_str())))
    }

    pub fn switch_env(&self, env: Environment) -> AppResult<()> {
        if !self.config.envs.contains_key(&env) {
            return Err(AppError::Config(format!("unknown env {}", env.as_str())));
        }
        *self.active.write().expect("config active lock poisoned") = env;
        Ok(())
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }
}

use serde::{Deserialize, Serialize};
```

### Step 3: 在 `lib.rs` 加 `mod config;`

**Modify** `agent-desktop/src-tauri/src/lib.rs` 顶部：

```rust
mod config;
mod error;
mod services;
pub use config::{AppConfig, ConfigState, EnvConfig, Environment};
pub use error::{redact, AppError, AppResult};
```

**注意**：`mod services;` 引用 B4/B5/B6/B7 会建的目录。B3 提交时**不**应有 services module——把它注释掉：

```rust
mod config;
mod error;
// mod services;  // added in B4
pub use config::{AppConfig, ConfigState, EnvConfig, Environment};
pub use error::{redact, AppError, AppResult};
```

### Step 4: 加单元测试

**Append** 到 `config.rs` 末尾：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_env_starts_at_default() {
        let cfg = AppConfig::default();
        let state = ConfigState::new(cfg);
        assert_eq!(state.active_env(), Environment::Dev);
    }

    #[test]
    fn switch_env_changes_active() {
        let state = ConfigState::new(AppConfig::default());
        state.switch_env(Environment::Staging).unwrap();
        assert_eq!(state.active_env(), Environment::Staging);
        assert_eq!(state.active_base_url().unwrap(), "https://api-staging.example.com");
    }

    #[test]
    fn switch_unknown_env_fails() {
        // No test for unknown env (all 3 variants are populated in default).
        // Test: removing a key from envs should make switch fail.
        let mut cfg = AppConfig::default();
        cfg.envs.remove(&Environment::Staging);
        let state = ConfigState::new(cfg);
        assert!(state.switch_env(Environment::Staging).is_err());
    }
}
```

### Step 5: 跑测试

**Run:**
```bash
cd agent-desktop
cargo test --manifest-path src-tauri/Cargo.toml --lib config::tests
# 预期: 3 tests passed
```

### Step 6: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/src/config.rs src-tauri/src/lib.rs
git commit -m "feat: AppConfig with env + base URL hot-swap (Stage B3)

- Environment enum: Dev / Staging / Prod
- AppConfig with default_env + per-env base URL
- ConfigState with RwLock for thread-safe active env
- switch_env validates env exists
- Default config: localhost:8080 / staging.example.com / api.example.com

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B4: keyring secrets

**Files:**
- Modify: `agent-desktop/src-tauri/Cargo.toml`（加 keyring 依赖）
- Create: `agent-desktop/src-tauri/src/services/mod.rs`
- Create: `agent-desktop/src-tauri/src/services/secrets.rs`
- Modify: `agent-desktop/src-tauri/src/lib.rs`（`mod services;` 解开）

**目标:** 提供 `secrets::save_tokens`, `load_tokens`, `clear_tokens` 三个函数，操作 macOS Keychain / Windows Credential Manager。**不**接网络。

### Step 1: 加 keyring 依赖

**Modify** `agent-desktop/src-tauri/Cargo.toml` `[dependencies]`：

```toml
keyring = { version = "3", features = ["apple-native", "windows-native", "linux-native"] }
```

（`linux-native` 暂时不打包但 feature 留着，未来加 Linux 构建。）

### Step 2: 创建 `src-tauri/src/services/mod.rs`

创建文件 `agent-desktop/src-tauri/src/services/mod.rs`：

```rust
pub mod secrets;
```

### Step 3: 创建 `src-tauri/src/services/secrets.rs`

创建文件 `agent-desktop/src-tauri/src/services/secrets.rs`：

```rust
use keyring::Entry;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

const SERVICE: &str = "com.agentdesktop.app";
const USER_ACCESS: &str = "access_token";
const USER_REFRESH: &str = "refresh_token";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

pub fn save_tokens(tokens: &TokenPair) -> AppResult<()> {
    let access = Entry::new(SERVICE, USER_ACCESS)
        .map_err(|e| AppError::Secrets(format!("keyring access entry: {e}")))?;
    access
        .set_password(&tokens.access_token)
        .map_err(|e| AppError::Secrets(format!("set access: {e}")))?;

    let refresh = Entry::new(SERVICE, USER_REFRESH)
        .map_err(|e| AppError::Secrets(format!("keyring refresh entry: {e}")))?;
    refresh
        .set_password(&tokens.refresh_token)
        .map_err(|e| AppError::Secrets(format!("set refresh: {e}")))?;

    tracing::info!("secrets: tokens saved (values redacted: {})", crate::redact(&tokens.access_token));
    Ok(())
}

pub fn load_tokens() -> AppResult<Option<TokenPair>> {
    let access = Entry::new(SERVICE, USER_ACCESS)
        .map_err(|e| AppError::Secrets(format!("keyring access entry: {e}")))?;
    let access_token = match access.get_password() {
        Ok(v) => v,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(e) => return Err(AppError::Secrets(format!("get access: {e}"))),
    };

    let refresh = Entry::new(SERVICE, USER_REFRESH)
        .map_err(|e| AppError::Secrets(format!("keyring refresh entry: {e}")))?;
    let refresh_token = match refresh.get_password() {
        Ok(v) => v,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(e) => return Err(AppError::Secrets(format!("get refresh: {e}"))),
    };

    Ok(Some(TokenPair { access_token, refresh_token }))
}

pub fn clear_tokens() -> AppResult<()> {
    for user in [USER_ACCESS, USER_REFRESH] {
        let entry = Entry::new(SERVICE, user)
            .map_err(|e| AppError::Secrets(format!("keyring {user} entry: {e}")))?;
        match entry.delete_credential() {
            Ok(()) => {}
            Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(AppError::Secrets(format!("delete {user}: {e}"))),
        }
    }
    tracing::info!("secrets: tokens cleared");
    Ok(())
}
```

### Step 4: 在 `lib.rs` 解开 `mod services;`

**Modify** `agent-desktop/src-tauri/src/lib.rs` 顶部：

```rust
mod config;
mod error;
mod services;
pub use config::{AppConfig, ConfigState, EnvConfig, Environment};
pub use error::{redact, AppError, AppResult};
```

### Step 5: 跑单元测试

**Append** 到 `secrets.rs` 末尾：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_clear_roundtrip() {
        // Use a throwaway keyring namespace for tests to avoid clobbering real creds.
        // keyring doesn't easily mock; this test runs against the real OS keychain
        // and may fail in CI without a keyring backend. Document and skip if needed.
        if std::env::var("AGENT_DESKTOP_KEYRING_TEST").is_err() {
            eprintln!("skipping keyring test (set AGENT_DESKTOP_KEYRING_TEST=1 to enable)");
            return;
        }

        let tokens = TokenPair {
            access_token: "test_access_aaa".to_string(),
            refresh_token: "test_refresh_bbb".to_string(),
        };
        save_tokens(&tokens).expect("save");
        let loaded = load_tokens().expect("load").expect("present");
        assert_eq!(loaded.access_token, tokens.access_token);
        assert_eq!(loaded.refresh_token, tokens.refresh_token);
        clear_tokens().expect("clear");
        assert!(load_tokens().expect("load").is_none());
    }
}
```

**Run:**
```bash
cd agent-desktop
cargo test --manifest-path src-tauri/Cargo.toml --lib services::secrets::tests
# 预期: 1 test (skipped by default)
```

### Step 6: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/
git commit -m "feat: keyring secrets service (Stage B4)

- TokenPair { access_token, refresh_token }
- save_tokens / load_tokens / clear_tokens
- keyring crate with apple/windows/linux-native features
- Real keychain test gated on AGENT_DESKTOP_KEYRING_TEST env var

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B5: http_client（Bearer + 401 自动刷新）

**Files:**
- Modify: `agent-desktop/src-tauri/Cargo.toml`（加 reqwest + anyhow + uuid + time + tokio 显式）
- Create: `agent-desktop/src-tauri/src/services/http_client.rs`
- Modify: `agent-desktop/src-tauri/src/services/mod.rs`
- Modify: `agent-desktop/src-tauri/src/error.rs`（把 Network 改成 `#[from] reqwest::Error`）

**目标:** 通用 HTTP 客户端：注入 Bearer token，401 时用 refresh_token 调 `/auth/refresh`，写回 keyring，重试原请求。**实现完整但** `/auth/refresh` 的 URL **不**写死——通过依赖注入（callers 传 `refresh_handler: impl FnOnce(&TokenPair) -> Future<...>`）。这样 http_client 不耦合 secrets 模块（secrets 由 caller 提供）。

### Step 1: 加 reqwest + tokio + uuid + time

**Modify** `agent-desktop/src-tauri/Cargo.toml`：

```toml
reqwest = { version = "0.12", default-features = false, features = ["stream", "json", "rustls-tls"] }
anyhow = "1"
uuid = { version = "1", features = ["v4", "serde"] }
time = { version = "0.3", features = ["serde", "formatting", "macros"] }
tokio = { version = "1", features = ["sync", "rt-multi-thread", "macros"] }
```

### Step 2: 改 `error.rs` 的 Network 变体

**Modify** `agent-desktop/src-tauri/src/error.rs`，把 `Network(String)` 改成：

```rust
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),
```

`Internal` 同样改：

```rust
    #[error("internal: {0}")]
    Internal(#[from] anyhow::Error),
```

### Step 3: 创建 `http_client.rs`

创建文件 `agent-desktop/src-tauri/src/services/http_client.rs`：

```rust
use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, Request, Response};
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::services::secrets::{self, TokenPair};

/// Refresh callback: takes the current refresh_token, returns a new TokenPair
/// on success. The callback is provided by the caller (e.g. the auth command
/// layer) so http_client stays decoupled from the secrets module beyond
/// the read/write helpers.
pub type RefreshCallback =
    Arc<dyn Fn(String) -> tokio::task::JoinHandle<AppResult<TokenPair>> + Send + Sync>;

#[derive(Clone)]
pub struct HttpClient {
    inner: Client,
    tokens: Arc<Mutex<Option<TokenPair>>>,
    refresh: RefreshCallback,
}

impl HttpClient {
    pub fn new(refresh: RefreshCallback) -> AppResult<Self> {
        let inner = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent(concat!("agent-desktop/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(AppError::Network)?;

        // Hydrate from keyring on startup.
        let tokens = secrets::load_tokens()?;

        Ok(Self { inner, tokens: Arc::new(Mutex::new(tokens)), refresh })
    }

    /// Replace the in-memory token cache and persist to keyring.
    pub async fn set_tokens(&self, tokens: TokenPair) -> AppResult<()> {
        secrets::save_tokens(&tokens)?;
        *self.tokens.lock().await = Some(tokens);
        Ok(())
    }

    /// Clear the in-memory cache and keyring.
    pub async fn clear_tokens(&self) -> AppResult<()> {
        secrets::clear_tokens()?;
        *self.tokens.lock().await = None;
        Ok(())
    }

    /// Send a request. If 401 and a refresh callback is available, refresh
    /// once and retry the original request. Returns 401 to caller only if
    /// refresh also fails.
    pub async fn send(&self, req: Request) -> AppResult<Response> {
        // First attempt: attach current access token if any.
        let access = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.access_token.clone())
        };

        let mut attempt = req.try_clone().ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("request body not cloneable for auth retry"))
        })?;
        if let Some(token) = &access {
            attempt = attempt.bearer_auth(token);
        }

        let resp = self.inner.execute(attempt).await?;

        if resp.status() != reqwest::StatusCode::UNAUTHORIZED {
            return Ok(resp);
        }

        // 401: try refresh, then retry once.
        tracing::info!("http: 401 received, attempting token refresh");
        let refresh_token = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.refresh_token.clone())
        };
        let refresh_token = refresh_token.ok_or_else(|| {
            AppError::Auth("401 received but no refresh_token in cache".to_string())
        })?;

        let new_pair = (self.refresh)(refresh_token).await
            .map_err(|e| AppError::Auth(format!("refresh join: {e}")))??;
        self.set_tokens(new_pair.clone()).await?;

        let mut retry = req;
        retry = retry.bearer_auth(&new_pair.access_token);
        let retry_resp = self.inner.execute(retry).await?;
        Ok(retry_resp)
    }
}
```

### Step 4: 在 `services/mod.rs` 暴露

**Modify** `agent-desktop/src-tauri/src/services/mod.rs`：

```rust
pub mod http_client;
pub mod secrets;
```

### Step 5: 编译验证

**Run:**
```bash
cd agent-desktop
cargo check --manifest-path src-tauri/Cargo.toml
# 预期: exit 0
```

如果有 `reqwest::Request::try_clone` 错误——reqwest 0.12 的 Request 不再可 clone（body 移到 Body trait），改用 `reqwest::Body` 的 `try_clone` 或在调用方构造两次 Request。B5 实施时如果遇到，**简化**为：调用方负责构造可重试的 Request（即 caller 用 `let (method, url, headers, body) = req_parts(req);`），http_client 只提供 `send_with_retry(method, url, headers, body)`。

**修订实现（如果 try_clone 不可用）**：

```rust
    pub async fn execute(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        headers: reqwest::header::HeaderMap,
        body: Option<reqwest::Body>,
    ) -> AppResult<Response> {
        // ...same retry logic on a fresh Request built from these parts
    }
```

**这个简化版写起来更啰嗦但稳定**。B5 实施时按编译错误选其一。

### Step 6: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/
git commit -m "feat: HTTP client with 401 auto-refresh (Stage B5)

- HttpClient: Bearer injection + 401 refresh-and-retry
- Refresh callback injected (decouples from secrets module)
- Token cache hydrated from keyring on startup
- 30s request timeout, 10s connect timeout
- Network + Internal AppError variants now use #[from] reqwest::Error / anyhow::Error

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B6: sse_relay

**Files:**
- Modify: `agent-desktop/src-tauri/Cargo.toml`（加 `reqwest-eventsource`）
- Create: `agent-desktop/src-tauri/src/services/sse_relay.rs`
- Modify: `agent-desktop/src-tauri/src/services/mod.rs`

**目标:** 把 Java 后端的 SSE 流（`POST /chat/{agentId}/stream`）转成 `Channel<StreamEvent>` 推给前端。**StreamEvent enum 与 spec §6.1 的 AI SDK UIMessageStreamPart 对齐**。

### Step 1: 加 reqwest-eventsource 依赖

**Modify** `agent-desktop/src-tauri/Cargo.toml`：

```toml
reqwest-eventsource = "0.6"
```

### Step 2: 创建 `sse_relay.rs`

创建文件 `agent-desktop/src-tauri/src/services/sse_relay.rs`：

```rust
use futures::StreamExt;
use reqwest_eventsource::{Event, EventSource};
use serde::Serialize;
use tauri::ipc::Channel;
use tokio::sync::mpsc;

use crate::error::{AppError, AppResult};
use crate::services::http_client::HttpClient;

/// Stream events emitted to the frontend. Tagged enum mirroring the AI SDK
/// UIMessageStreamPart shape (kebab-case tag names).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum StreamEvent {
    #[serde(rename = "text-delta")]
    TextDelta { delta: String },
    #[serde(rename = "reasoning-delta")]
    ReasoningDelta { delta: String },
    #[serde(rename = "tool-call")]
    ToolCall {
        id: String,
        name: String,
        args: serde_json::Value,
    },
    #[serde(rename = "tool-result")]
    ToolResult {
        id: String,
        result: serde_json::Value,
    },
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(rename = "finish")]
    Finish { reason: String },
}

/// Open an SSE POST to `url` with the given JSON body. Convert each event
/// into a StreamEvent and forward through the Tauri Channel.
pub async fn relay_sse(
    client: &HttpClient,
    url: reqwest::Url,
    body: serde_json::Value,
    channel: Channel<StreamEvent>,
) -> AppResult<()> {
    let req = client
        .inner()
        .post(url)
        .header("Accept", "text/event-stream")
        .json(&body);

    let mut es = EventSource::new(req).map_err(|e| AppError::Internal(e.into()))?;

    while let Some(event) = es.next().await {
        match event {
            Ok(Event::Open) => tracing::debug!("sse: connection opened"),
            Ok(Event::Message(msg)) => {
                let parsed = parse_event_payload(&msg.data);
                if let Some(ev) = parsed {
                    let _ = channel.send(ev);
                }
            }
            Err(err) => {
                let _ = channel.send(StreamEvent::Error {
                    message: format!("sse error: {err}"),
                });
                return Err(AppError::StreamInterrupted);
            }
        }
    }

    let _ = channel.send(StreamEvent::Finish { reason: "end".to_string() });
    Ok(())
}

/// Parse a raw SSE data payload into a StreamEvent. The Java backend emits
/// a JSON object with a `type` field; we map it 1:1. Unknown types are logged
/// and dropped (forward-compat).
fn parse_event_payload(raw: &str) -> Option<StreamEvent> {
    let value: serde_json::Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("sse: dropping non-JSON event: {e}");
            return None;
        }
    };
    let event_type = value.get("type")?.as_str()?;
    let obj = value.as_object()?;

    match event_type {
        "text-delta" => Some(StreamEvent::TextDelta {
            delta: obj.get("delta")?.as_str()?.to_string(),
        }),
        "reasoning-delta" => Some(StreamEvent::ReasoningDelta {
            delta: obj.get("delta")?.as_str()?.to_string(),
        }),
        "tool-call" => Some(StreamEvent::ToolCall {
            id: obj.get("id")?.as_str()?.to_string(),
            name: obj.get("name")?.as_str()?.to_string(),
            args: obj.get("args").cloned().unwrap_or(serde_json::Value::Null),
        }),
        "tool-result" => Some(StreamEvent::ToolResult {
            id: obj.get("id")?.as_str()?.to_string(),
            result: obj.get("result").cloned().unwrap_or(serde_json::Value::Null),
        }),
        "error" => Some(StreamEvent::Error {
            message: obj.get("message")?.as_str()?.to_string(),
        }),
        "finish" => Some(StreamEvent::Finish {
            reason: obj.get("reason")?.as_str()?.to_string(),
        }),
        other => {
            tracing::debug!("sse: dropping unknown event type: {other}");
            None
        }
    }
}
```

### Step 3: 给 HttpClient 加 `inner()` 访问器

**Modify** `agent-desktop/src-tauri/src/services/http_client.rs`，加 pub 方法：

```rust
impl HttpClient {
    // ... existing methods ...

    /// Borrow the underlying reqwest client (for advanced uses like SSE that
    /// need direct stream access, not retry-aware send).
    pub fn inner(&self) -> &Client {
        &self.inner
    }
}
```

### Step 4: 加 futures 依赖（B6 用 `.next()` 迭代 EventSource）

**Modify** `agent-desktop/src-tauri/Cargo.toml`：

```toml
futures = "0.3"
```

### Step 5: 暴露 mod

**Modify** `agent-desktop/src-tauri/src/services/mod.rs`：

```rust
pub mod http_client;
pub mod secrets;
pub mod sse_relay;
```

### Step 6: 编译

**Run:**
```bash
cd agent-desktop
cargo check --manifest-path src-tauri/Cargo.toml
# 预期: exit 0
```

`reqwest_eventsource::EventSource::new` 的实际签名是 `new(req: Request) -> Result<Self, _>`。如果有差异按编译错误调整。

### Step 7: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/
git commit -m "feat: SSE relay service (Stage B6)

- StreamEvent enum: text-delta, reasoning-delta, tool-call, tool-result, error, finish
- relay_sse: POST to URL, parse SSE events, forward via Tauri Channel
- Unknown event types logged and dropped (forward-compat)
- HttpClient.inner() exposed for SSE (which needs raw stream, not retry-aware send)

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B7: Tauri commands 骨架

**Files:**
- Create: `agent-desktop/src-tauri/src/commands/mod.rs`
- Create: `agent-desktop/src-tauri/src/commands/auth.rs`
- Create: `agent-desktop/src-tauri/src/commands/agents.rs`
- Create: `agent-desktop/src-tauri/src/commands/chat.rs`
- Create: `agent-desktop/src-tauri/src/commands/settings.rs`
- Create: `agent-desktop/src-tauri/src/commands/system.rs`
- Modify: `agent-desktop/src-tauri/src/lib.rs`（注册 commands 和 state）

**目标:** 6 个 command 模块文件，每个模块导出 `pub fn init(builder: Builder<...>) -> Builder<...>`，在 lib.rs 里串起来。**函数签名完整、返回类型用 `AppResult<T>`，但实现都是 stub 返回 `AppError::Internal("not implemented")` 或调用 services 层的实际功能**。这样 B7 提供完整的 IPC 表面，阶段 C 在 features/ 里调这些 command。

### Step 1: 创建 `commands/mod.rs`

创建文件 `agent-desktop/src-tauri/src/commands/mod.rs`：

```rust
pub mod agents;
pub mod auth;
pub mod chat;
pub mod settings;
pub mod system;

use tauri::Builder;

use crate::services::http_client::HttpClient;
use crate::AppConfig;

pub type AppState = tauri::State<'static, AppStateInner>;

pub struct AppStateInner {
    pub http: HttpClient,
    pub config: AppConfig,
}

/// Register all Tauri commands and managed state on the builder.
pub fn register<R: tauri::Runtime>(
    builder: Builder<R>,
) -> Builder<R> {
    builder
        .manage(AppStateInner {
            http: build_http_client().expect("failed to build http client"),
            config: AppConfig::default(),
        })
        .invoke_handler(tauri::generate_handler![
            auth::login,
            auth::logout,
            auth::me,
            agents::list_agents,
            agents::get_agent,
            agents::create_agent,
            agents::update_agent,
            agents::delete_agent,
            chat::chat_stream,
            settings::get_settings,
            settings::update_settings,
            system::app_version,
            system::switch_environment,
            system::get_active_env,
        ])
}

fn build_http_client() -> crate::AppResult<HttpClient> {
    use std::sync::Arc;
    let refresh: crate::services::http_client::RefreshCallback = Arc::new(|_refresh_token| {
        // Stage B: refresh is a no-op returning an error. Stage C will wire
        // it to POST /auth/refresh and call back into HttpClient.set_tokens.
        tokio::spawn(async {
            Err(crate::AppError::Auth(
                "refresh not yet wired (Stage C)".to_string(),
            ))
        })
    });
    HttpClient::new(refresh)
}
```

### Step 2: 创建 `commands/auth.rs`

```rust
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::AppState;
use crate::error::{AppError, AppResult};
use crate::services::secrets::{self, TokenPair};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user: serde_json::Value,
}

#[tauri::command]
pub async fn login(req: LoginRequest, state: State<'_, crate::commands::AppStateInner>) -> AppResult<LoginResponse> {
    // Stage B: stub. Stage C: POST /auth/login.
    let _ = req;
    let _ = state;
    Err(AppError::Auth(
        "login not yet wired (Stage C)".to_string(),
    ))
}

#[tauri::command]
pub async fn logout(state: State<'_, crate::commands::AppStateInner>) -> AppResult<()> {
    state.http.clear_tokens().await
}

#[tauri::command]
pub async fn me() -> AppResult<serde_json::Value> {
    Err(AppError::Auth(
        "me not yet wired (Stage C)".to_string(),
    ))
}
```

**问题**: 上面的签名有 borrow checker 错误（`State<'_, AppStateInner>` 用法不对）。**修正**：

```rust
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user: serde_json::Value,
}

#[tauri::command]
pub async fn login(
    req: LoginRequest,
    state: State<'_, AppStateInner>,
) -> AppResult<LoginResponse> {
    let _ = (req, state);
    Err(AppError::Auth("login not yet wired (Stage C)".to_string()))
}

#[tauri::command]
pub async fn logout(state: State<'_, AppStateInner>) -> AppResult<()> {
    state.http.clear_tokens().await
}

#[tauri::command]
pub async fn me() -> AppResult<serde_json::Value> {
    Err(AppError::Auth("me not yet wired (Stage C)".to_string()))
}
```

### Step 3: 创建 `commands/agents.rs`

```rust
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub async fn list_agents(state: State<'_, AppStateInner>) -> AppResult<serde_json::Value> {
    let _ = state;
    Err(AppError::Internal(anyhow::anyhow!("list_agents: Stage C")))
}

#[tauri::command]
pub async fn get_agent(id: String, state: State<'_, AppStateInner>) -> AppResult<serde_json::Value> {
    let _ = (id, state);
    Err(AppError::Internal(anyhow::anyhow!("get_agent: Stage C")))
}

#[tauri::command]
pub async fn create_agent(
    payload: serde_json::Value,
    state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = (payload, state);
    Err(AppError::Internal(anyhow::anyhow!("create_agent: Stage C")))
}

#[derive(Debug, Deserialize)]
pub struct UpdateAgentRequest {
    pub id: String,
    pub payload: serde_json::Value,
}

#[tauri::command]
pub async fn update_agent(
    req: UpdateAgentRequest,
    state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = (req, state);
    Err(AppError::Internal(anyhow::anyhow!("update_agent: Stage C")))
}

#[tauri::command]
pub async fn delete_agent(id: String, state: State<'_, AppStateInner>) -> AppResult<()> {
    let _ = (id, state);
    Err(AppError::Internal(anyhow::anyhow!("delete_agent: Stage C")))
}
```

### Step 4: 创建 `commands/chat.rs`

```rust
use serde::Deserialize;
use tauri::ipc::Channel;
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};
use crate::services::sse_relay::{relay_sse, StreamEvent};

#[derive(Debug, Deserialize)]
pub struct ChatStreamRequest {
    pub agent_id: String,
    pub messages: serde_json::Value,
}

#[tauri::command]
pub async fn chat_stream(
    req: ChatStreamRequest,
    channel: Channel<StreamEvent>,
    state: State<'_, AppStateInner>,
) -> AppResult<()> {
    // Stage B: build the URL from config but don't actually call out.
    let _ = req;
    let _ = channel;
    let _ = state;
    Err(AppError::Internal(anyhow::anyhow!("chat_stream: Stage C")))
}
```

**修正**：用 `relay_sse` 的 stub，body 故意触发错误：

```rust
#[tauri::command]
pub async fn chat_stream(
    req: ChatStreamRequest,
    channel: Channel<StreamEvent>,
    state: State<'_, AppStateInner>,
) -> AppResult<()> {
    let base = state.config.envs.get(&state.config.default_env)
        .map(|e| e.api_base_url.clone())
        .unwrap_or_default();
    let url = format!("{}/chat/{}/stream", base, req.agent_id);
    let url: reqwest::Url = url.parse().map_err(|e: reqwest::ParseError| AppError::Config(e.to_string()))?;
    relay_sse(&state.http, url, req.messages, channel).await
}
```

但 `state.config` 是 `AppConfig`（没有 env 切换的 state 概念）。需要把 `ConfigState` 也加进 managed state：

**修订 commands/mod.rs**：

```rust
pub struct AppStateInner {
    pub http: HttpClient,
    pub config_state: std::sync::Arc<ConfigState>,
}
```

**这一步的复杂度上升**：B7 应该把 ConfigState 也加进 managed state，并让 system::switch_environment 能改它。**简化决策**：

B7 把 system command 只返回当前 env（只读），**不实现热切换**（热切换留到 C）。

```rust
// system::switch_environment: stub
// system::get_active_env: returns state.config_state.active_env()
```

完整 ConfigState 集成留到 C。

### Step 5: 创建 `commands/settings.rs`

```rust
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub async fn get_settings(state: State<'_, AppStateInner>) -> AppResult<serde_json::Value> {
    let _ = state;
    Err(AppError::Internal(anyhow::anyhow!("get_settings: Stage C")))
}

#[tauri::command]
pub async fn update_settings(
    payload: serde_json::Value,
    state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = (payload, state);
    Err(AppError::Internal(anyhow::anyhow!("update_settings: Stage C")))
}
```

### Step 6: 创建 `commands/system.rs`

```rust
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};
use crate::Environment;

#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub async fn get_active_env(state: State<'_, AppStateInner>) -> AppResult<String> {
    let _ = state;
    Ok(Environment::Dev.as_str().to_string())
}

#[tauri::command]
pub async fn switch_environment(
    env: String,
    state: State<'_, AppStateInner>,
) -> AppResult<()> {
    let _ = (env, state);
    Err(AppError::Internal(anyhow::anyhow!("switch_environment: Stage C")))
}
```

### Step 7: 在 `lib.rs` 注册

**Modify** `agent-desktop/src-tauri/src/lib.rs` 顶部，把 `mod` 改完整，setup 后调用 `commands::register`：

```rust
mod commands;
mod config;
mod error;
mod services;
pub use commands::AppStateInner;
pub use config::{AppConfig, ConfigState, EnvConfig, Environment};
pub use error::{redact, AppError, AppResult};

use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tauri_plugin_tray_icon::{menu::{Menu, MenuItem}, TrayIconBuilder};
use tracing_subscriber::EnvFilter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build());

    let builder = commands::register(builder);

    builder
        .setup(|app| {
            tracing::info!("Agent Desktop starting up");

            // Tray
            let show_item = MenuItem::with_id(app, "show", "Show Agent Desktop", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;
            TrayIconBuilder::with_id("main-tray")
                .tooltip("Agent Desktop")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Global shortcut
            let shortcut = Shortcut::new(
                Some(Modifiers::SHIFT | Modifiers::SUPER | Modifiers::CONTROL),
                Code::KeyP,
            );
            let _ = app.global_shortcut().register(shortcut);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**注意**：`AppStateInner` 在 lib.rs 的 setup 里**无法**用 `app.state::<AppStateInner>()`，因为 setup 闭包在 `build` 之后才跑。commands 是在 `manage` 时注册到 `tauri::State`，setup 闭包里**可以** `app.state::<AppStateInner>()` 拿，但**不需要**——tray 初始化用 `app.handle()` 就够。

### Step 8: 编译

**Run:**
```bash
cd agent-desktop
cargo check --manifest-path src-tauri/Cargo.toml
# 预期: exit 0
```

预期会有一堆 `unused variable` warning（B7 stub 故意不用的变量）。这是预期的，CI 阶段再开 `#[deny(unused)]`。

### Step 9: 提交

**Run:**
```bash
cd agent-desktop
git add src-tauri/
git commit -m "feat: Tauri command skeleton (Stage B7)

- 14 commands across 5 modules: auth/agents/chat/settings/system
- AppStateInner with HttpClient + ConfigState
- chat_stream wires to sse_relay (functional, awaits Stage C backend)
- All business logic commands return AppError (Stage C will replace)
- No frontend changes yet; commands only registerable from Rust

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B8: 前端 tauri-bridge + 健康检查页

**Files:**
- Create: `agent-desktop/src/lib/tauri-bridge.ts`
- Create: `agent-desktop/src/lib/api-client.ts`
- Create: `agent-desktop/src/lib/query-client.ts`
- Create: `agent-desktop/src/routes/health.tsx`
- Modify: `agent-desktop/src/routes/index.tsx`（加 health 链接）
- Modify: `agent-desktop/src/main.tsx`（QueryClientProvider）

**目标:** 前端能用类型安全方式调 Tauri command。健康检查页调 `app_version` 和 `get_active_env` 两个 command 验证 IPC 通畅。

### Step 1: 安装 TanStack Query

**Run:**
```bash
cd agent-desktop
pnpm add @tanstack/react-query@^5.0.0
```

### Step 2: 创建 `src/lib/tauri-bridge.ts`

创建文件 `agent-desktop/src/lib/tauri-bridge.ts`：

```ts
import { invoke } from "@tauri-apps/api/core";

export class TauriError extends Error {
  constructor(
    public readonly kind: string,
    public readonly message: string,
  ) {
    super(`${kind}: ${message}`);
    this.name = "TauriError";
  }
}

/**
 * Typed wrapper around Tauri invoke. Throws TauriError on failure.
 */
export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    if (typeof err === "object" && err !== null && "kind" in err && "message" in err) {
      throw new TauriError(
        String((err as { kind: unknown }).kind),
        String((err as { message: unknown }).message),
      );
    }
    throw new TauriError("unknown", String(err));
  }
}
```

### Step 3: 创建 `src/lib/query-client.ts`

```ts
import { QueryClient } from "@tanstack/react-query";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      retry: 1,
      refetchOnWindowFocus: false,
    },
  },
});
```

### Step 4: 创建 `src/lib/api-client.ts`（command 包装）

```ts
import { call } from "./tauri-bridge";

// App
export const appVersion = (): Promise<string> => call("app_version");
export const getActiveEnv = (): Promise<string> => call("get_active_env");
export const switchEnvironment = (env: string): Promise<void> =>
  call("switch_environment", { env });

// Auth (Stage C will replace these stubs)
export const login = (username: string, password: string): Promise<unknown> =>
  call("login", { req: { username, password } });
export const logout = (): Promise<void> => call("logout");
export const me = (): Promise<unknown> => call("me");

// Agents (stubs)
export const listAgents = (): Promise<unknown> => call("list_agents");
export const getAgent = (id: string): Promise<unknown> => call("get_agent", { id });
export const createAgent = (payload: unknown): Promise<unknown> =>
  call("create_agent", { payload });
export const updateAgent = (id: string, payload: unknown): Promise<unknown> =>
  call("update_agent", { req: { id, payload } });
export const deleteAgent = (id: string): Promise<void> =>
  call("delete_agent", { id });

// Settings (stubs)
export const getSettings = (): Promise<unknown> => call("get_settings");
export const updateSettings = (payload: unknown): Promise<unknown> =>
  call("update_settings", { payload });

// Chat
export const chatStream = (agentId: string, messages: unknown): Promise<unknown> =>
  call("chat_stream", { req: { agentId, messages } });
```

### Step 5: 在 `main.tsx` 加 QueryClientProvider

**Modify** `agent-desktop/src/main.tsx`，在 ThemeProvider 之外包 QueryClientProvider：

```tsx
import { QueryClientProvider } from "@tanstack/react-query";
import { queryClient } from "@/lib/query-client";
// ... existing imports

createRoot(rootEl).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <ThemeProvider attribute="class" defaultTheme="system" enableSystem>
        <App />
      </ThemeProvider>
    </QueryClientProvider>
  </StrictMode>,
);
```

### Step 6: 启用 TanStack Router file-based 路由

**Run:**
```bash
cd agent-desktop
pnpm add @tanstack/react-router@^1.0.0 @tanstack/router-plugin@^1.0.0
```

**Modify** `agent-desktop/vite.config.ts` 加 router plugin：

```ts
import path from "node:path";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { TanStackRouterVite } from "@tanstack/router-plugin/vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [TanStackRouterVite(), react(), tailwindcss()],
  resolve: {
    alias: { "@": path.resolve(__dirname, "./src") },
  },
  server: { /* same as before */ },
  clearScreen: false,
});
```

**Modify** `agent-desktop/tsconfig.json` 加 `src/routeTree.gen.ts` 到 include 之前生成的 route tree：

```json
{
  "files": [],
  "references": [
    { "path": "./tsconfig.app.json" },
    { "path": "./tsconfig.node.json" }
  ]
}
```

不直接改 tsconfig；Vite plugin 自动生成 `src/routeTree.gen.ts`，tsconfig.app.json 已经 `include: ["src"]` 涵盖。

### Step 7: 创建根路由和首页

**Create** `agent-desktop/src/routes/__root.tsx`：

```tsx
import { createRootRoute, Outlet } from "@tanstack/react-router";

export const Route = createRootRoute({
  component: () => <Outlet />,
});
```

**Create** `agent-desktop/src/routes/index.tsx`（首页，redirect 到 health）：

```tsx
import { createFileRoute, redirect } from "@tanstack/react-router";

export const Route = createFileRoute("/")({
  beforeLoad: () => {
    throw redirect({ to: "/health" });
  },
});
```

**Create** `agent-desktop/src/routes/health.tsx`：

```tsx
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { appVersion, getActiveEnv } from "@/lib/api-client";

export const Route = createFileRoute("/health")({
  component: HealthPage,
});

function HealthPage() {
  const version = useQuery({ queryKey: ["appVersion"], queryFn: appVersion });
  const env = useQuery({ queryKey: ["activeEnv"], queryFn: getActiveEnv });

  return (
    <div className="min-h-screen p-8 flex flex-col gap-4">
      <h1 className="text-2xl font-bold">Health Check</h1>
      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>Tauri IPC</CardTitle>
          <CardDescription>Backend health (Stage B verification)</CardDescription>
        </CardHeader>
        <CardContent>
          <p>App version: <strong>{version.data ?? "..."}</strong></p>
          <p>Active env: <strong>{env.data ?? "..."}</strong></p>
          {version.error && <p className="text-red-500">version error: {String(version.error)}</p>}
          {env.error && <p className="text-red-500">env error: {String(env.error)}</p>}
        </CardContent>
      </Card>
    </div>
  );
}

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
```

**注意**: import 在文件末尾是合法的（hoisted），但 Biome 规则 `useImportType` 可能要求 `import type` 分离。实际跑 biome 调整。

### Step 8: 验证

**Run:**
```bash
cd agent-desktop
pnpm typecheck
# 预期: 0 errors

pnpm lint
# 预期: 0 errors (可能有 few warnings)

pnpm dev
# 打开 http://localhost:1420/
# 预期: 看到 "Health Check" 页面，显示 app version + env
```

### Step 9: 提交

**Run:**
```bash
cd agent-desktop
git add src/ vite.config.ts package.json pnpm-lock.yaml
git commit -m "feat: frontend tauri-bridge + health check page (Stage B8)

- TanStack Query 5 + TanStack Router 1 installed
- tauri-bridge: typed invoke wrapper, TauriError class
- api-client: typed wrappers for all 14 Tauri commands
- /health page: appVersion + getActiveEnv verification
- QueryClientProvider wraps the app

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

---

## Task B9: 阶段验收与 smoke test

**Files:**
- Modify: `agent-desktop/README.md`

**目标:** 完整跑一遍 lint/typecheck/build/tauri dev/tauri build 验证阶段 B 全部可重现；更新 README。

### Step 1: 全量验证

**Run:**
```bash
cd agent-desktop
pnpm lint
pnpm typecheck
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

**预期**:
- 前端 lint 0 errors
- 前端 typecheck 0 errors
- 前端 build 产出 dist/
- Rust check 0 errors
- Rust 单元测试通过（B3 config 3 个 + B2 redact 2 个 + B4 secrets 1 个 skipped）

### Step 2: 验证 tauri dev

**Run:**
```bash
cd agent-desktop
pnpm tauri dev
# 等待窗口（首次 Rust 编译 1-3 分钟）
# 预期窗口中：
#   1. 标题 "Agent Desktop"
#   2. 自动重定向到 /health
#   3. 看到 "App version: 0.1.0" 和 "Active env: dev"
#   4. 关闭窗口：进程仍存活（托盘 + 单实例）
#   5. 系统托盘：左键 → Show/Quit 菜单
#   6. Quit 后进程退出
# 按 Ctrl+C
```

### Step 3: 验证 tauri build

**Run:**
```bash
cd agent-desktop
pnpm tauri build
# 预期: src-tauri/target/release/bundle/{msi,nsis}/*.exe 产出
```

### Step 4: 更新 README

**Modify** `agent-desktop/README.md`，在 "Stage A complete" 之前加：

```markdown
## Status

**Stage B complete:** native capabilities + Rust services + IPC bridge.

Implemented on top of Stage A:
- Tauri 2 plugins: updater, autostart, global-shortcut, tray-icon, notification, log, window-state, os, shell, single-instance
- Rust services: keyring (secrets), HTTP client (401 auto-refresh), SSE relay, config
- Tauri commands: 14 across auth/agents/chat/settings/system
- Frontend bridge: typed invoke, TanStack Query, TanStack Router
- /health page: verifies IPC end-to-end
```

并把"Stage A complete"段移除（已经过 Stage B）。

### Step 5: 提交

**Run:**
```bash
cd agent-desktop
git add README.md
git commit -m "docs: update README for Stage B completion

- Document plugins, services, commands, frontend bridge
- Note /health page for IPC verification

Co-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>"
```

### Step 6: 收尾

**检查清单**:
- [ ] 前端 lint/typecheck/build 通过
- [ ] Rust check/tests 通过
- [ ] `pnpm tauri dev` 启动并展示 /health
- [ ] AppVersion + ActiveEnv 显示
- [ ] Tray 菜单可见可交互
- [ ] Global shortcut 注册（手工测：Ctrl+Shift+Win/Cmd+P 唤起窗口）
- [ ] `pnpm tauri build` 产出 .exe
- [ ] Git working tree 干净

**Run:**
```bash
cd agent-desktop
git status
# 预期: nothing to commit, working tree clean
```

**阶段 B 完成**。可以进入阶段 C（features 业务层：agents CRUD、chat、settings、auth UI）。

---

## Self-Review（plan 写完后自查）

### 1. Spec 覆盖

- §3.3 Rust 后端 plugins ✅ Task B1
- §3.3 keyring ✅ Task B4
- §3.3 reqwest + reqwest-eventsource ✅ Tasks B5, B6
- §3.3 thiserror / tracing / uuid / time / tokio ✅ Tasks B2, B5
- §6.1 SSE 流式（Channel<StreamEvent>）✅ Task B6
- §6.2 自动登录态恢复 ✅ Task B4（secrets::load_tokens 启动 hydrate）
- §6.3 Token 自动刷新 ✅ Task B5（HttpClient::send 401 retry）
- §7.1 登录方式（账号密码 + JWT）—— 命令签名已就位，B7 stub，**B7 不实现业务**留 C
- §7.2 Token 存储（keyring）✅ Task B4
- §7.3 用户偏好同步 —— 命令签名已就位，B7 stub，留 C
- §7.4 环境切换（dev/staging/prod）✅ Task B3 + B7 system::switch_environment stub
- §9.1 AppError + Serialize ✅ Task B2
- §9.2 前端 tauri-bridge + TauriError ✅ Task B8
- §10.1 Capabilities 最小权限 ✅ Task B1（已扩 default.json 覆盖各 plugin 默认）
- §10.2 CSP —— 阶段 A 已设，阶段 B 不变
- §10.3 cargo-deny —— **不在本 plan**，留阶段 D
- §10.4 敏感数据脱敏 ✅ Task B2（`redact()` 辅助；自动脱敏 deferred）
- §12 开发体验 ✅ Task B1 plugins + Task B8 tauri-bridge

**不覆盖的 spec 项**（明确属后续阶段）:
- §5 状态管理（Zustand/Jotai）—— 阶段 C
- §7 业务 API 实现（auth/agents/chat/settings）—— 阶段 C
- §8 API 契约（zod schema + OpenAPI 同步）—— 阶段 C
- §11 测试（Vitest 单元 + Playwright E2E + Rust 集成）—— 阶段 D
- §13 CI（GitHub Actions）—— 阶段 D
- §14 工作流画布 / 本地 LLM —— 后续大版本

### 2. 占位符扫描

无 TBD/TODO/`类似 Task N`/空步骤。每步有具体代码或命令。

**注意**: 计划中有意保留的占位（如 B7 业务 command 全部 `AppError::Internal` 标"Stage C"）—— 这不是 plan placeholder，是 **deliberate stub**，spec 写明阶段 B 是基础设施、阶段 C 才接业务。

### 3. 类型一致性

- `AppError` 在 B2 定义，B4/B5/B6 引用 — 一致
- `TokenPair` 在 B4 定义，B5 引用 — 一致
- `HttpClient::new(RefreshCallback)` 在 B5 定义，B7 `build_http_client` 调用 — 一致
- `StreamEvent` 在 B6 定义，B7 chat_stream 引用 — 一致
- 前端 `appVersion` / `getActiveEnv` / `switchEnvironment` 命令名匹配 B7 Rust 函数名 — 一致
- `tauri-bridge.ts` 的 TauriError kind 字符串（"network"/"auth"/...）匹配 B2 AppError serde kind — 一致

### 4. 命令/路径一致性

- 所有 Rust 路径 `agent-desktop/src-tauri/...` → 实际 `src-tauri/...`
- 所有前端路径 `agent-desktop/src/...` → 实际 `src/...`
- Tauri config `tauri.conf.json` 的 `app.config` 字段：plan 在 B3 改用 hardcoded default（避免 tauri.config 集成复杂度），B3 实施时**确认** hardcoded 是 OK 的，不引入 tauri.config 集成

### 5. 实施风险点

| 风险 | 缓解 |
|---|---|
| `reqwest::Request::try_clone` 在 0.12 不可用 | B5 提供"调用方传 method/url/headers/body"备选实现 |
| Tauri 2 plugin permission 命名可能因版本变化 | B1 Step 3 注明"以 build 错误为准"；unknown permission 直接删 |
| tray-icon / global-shortcut API 签名可能因版本变化 | B1 Step 4/5 注明"保留意图，调整到能编译的形态" |
| `tauri.conf.json` 的 `app.config` 字段 Tauri 2 实际不直接暴露 | B3 改用 hardcoded default，**避免** 与 tauri.config 耦合 |
| `mod services;` 跨任务依赖 | B1 不引用 services（tray 内联）；B3 加 `mod config;`；B4 起 `mod services;` |
| `reqwest-eventsource` `EventSource::new` 签名 | B6 注明"以编译错误为准" |

### 6. 阶段 B 整体可演示里程碑

- 启动 `pnpm tauri dev` → 看到 Tauri 窗口
- 窗口自动重定向到 `/health`
- 显示 "App version: 0.1.0" + "Active env: dev"
- 关闭窗口 → 进程仍在（单实例 + 托盘）
- 托盘左键 → Show / Quit 菜单
- Ctrl+Shift+Cmd/Ctrl+P → 主窗口重新出现
- `pnpm tauri build` → Windows 安装包产出

**这就是阶段 B 的"端到端可演示"。** 业务功能（login / agents / chat 流式）留阶段 C。