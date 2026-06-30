---
description: 规则 05 - 日志含 password/token/secret 字段必须过 redact()
metadata:
  type: project
---

# 05-secret-redaction

## 规则

任何 `tracing::*!` / `log::*!` 调用，其字段名或格式化参数命中敏感关键字，必须经过 `crate::redact()` 包装。

**敏感关键字**：`password` / `token` / `secret` / `auth` / `bearer` / `api_key`

`redact()` 规则（已实现于 `src-tauri/src/error.rs`）：

- 长度 < 8 → 全替换为 `***`
- 长度 ≥ 8 → 保留首末各 2 字符，中间 `***`

## 触发场景

- 新增 Rust 日志调用
- 修改 `HttpClient::execute()` 的 trace 点
- 修改 `secrets.rs` 的 save/load/clear
- 修改 `commands/auth.rs` 的 login/logout

## 反例

```rust
// ❌ 直接打印
tracing::info!("login attempt for {} with password {}", username, password);
tracing::info!("token: {}", access_token);
tracing::debug!("api_key={}", api_key);

// ❌ 含敏感字段的结构体 Debug
#[derive(Debug)]
struct LoginRequest {
    username: String,
    password: String,  // Debug 会泄露
}
tracing::info!("login req: {:?}", req);
```

```rust
// ❌ 错误信息含敏感字段
return Err(AppError::Auth(format!("invalid token: {}", access_token)));
// 错误序列化到前端，明文泄露
```

## 正例

```rust
// ✅ 短串全掩
tracing::info!("login attempt for {} with password {}", username, redact(password));

// ✅ 长串保留首末
tracing::info!("token: {}", redact(&access_token));

// ✅ Debug 派生去敏感字段
#[derive(Debug)]
struct LoginRequest {
    username: String,
    #[debug(skip)]  // 或手动 Debug impl
    password: String,
}
```

```rust
// ✅ 错误信息不含原始值
return Err(AppError::Auth("invalid token".to_string()));
// 仅状态描述，无值
```

## 前端日志同样约束

```ts
// ❌ src/**/*.ts
console.log("login resp:", response);
if (response.tokens) console.log(response.tokens);  // 灾难

// ✅
console.log("login success, user:", response.user);
// 不打 tokens 字段
```

## 自动检查

- **强制层**：字符串层（`block-token-leak.sh`）
- **审查层**：`security-auditor` agent 做深度扫描
- **测试**：`error.rs::tests::redact_short` / `redact_long` 已存在；新增敏感字段时加测试

## 加新敏感字段时

1. 在 `crate::redact()` 不需要改（已通用）
2. 在 `security-auditor` agent prompt 加入新关键字
3. 在本规则「敏感关键字」列表追加

**Why:** 日志是第二大泄露面（第一是前端 DevTools）。一旦生产环境开启 info 级 trace，明文 token 立刻出现在 `tracing` 输出文件。
**How to apply:** 写任何日志前问自己「这字段如果出现在 CloudWatch / Loki 里会怎样」。