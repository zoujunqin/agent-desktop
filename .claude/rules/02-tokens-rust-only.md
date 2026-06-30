---
description: 规则 02 - access_token / refresh_token 只在 Rust keyring；前端禁止持有
metadata:
  type: project
---

# 02-tokens-rust-only

## 规则

`access_token` 与 `refresh_token` 的**唯一合法存储**是 Rust 进程内的 `keyring` 抽象（OS Keychain）。

- ✅ Rust `HttpClient` 持有 `Arc<Mutex<Option<TokenPair>>>`（从 keyring 加载）
- ✅ Rust `secrets::save_tokens/load_tokens/clear_tokens` 操作 keyring
- ❌ 前端 React 持有 `access_token`
- ❌ 前端 `localStorage.setItem('access_token', ...)`
- ❌ 前端 `console.log(response.tokens)`
- ❌ URL 含 `?token=...` query 参数

## 触发场景

下列改动会触发本规则审查：

- 新增登录/登出/刷新逻辑
- 修改 `src-tauri/src/services/secrets.rs`
- 修改 `src-tauri/src/services/http_client.rs`
- 修改 `src/lib/api-client.ts`
- 新增任何接收 `LoginResponse { user, tokens }` 的 React 代码

## 反例

```ts
// ❌ src/lib/api-client.ts
export const login = async (username: string, password: string) => {
  const resp = await call<{ user: User; tokens: TokenPair }>("login", {
    req: { username, password },
  });
  localStorage.setItem("access_token", resp.tokens.access_token);  // 灾难
  return resp.user;
};
```

```ts
// ❌ src/features/auth/useLogin.ts
const { data } = useMutation({
  mutationFn: login,
  onSuccess: (resp) => {
    console.log("logged in with token", resp.tokens.access_token);  // 日志泄露
  },
});
```

```rust
// ❌ src-tauri/src/commands/auth.rs
#[derive(Serialize)]
pub struct LoginResponse {
    pub user: User,
    pub access_token: String,    // 不应序列化回前端
    pub refresh_token: String,  // 灾难
}
```

## 正例

```rust
// ✅ src-tauri/src/commands/auth.rs
#[derive(Serialize)]
pub struct LoginResponse {
    pub user: User,
    // tokens 仅 Rust 内部使用，登录成功后 set_tokens() 写 keyring
    // 不出现在 Serialize 输出
}
```

```ts
// ✅ src/lib/api-client.ts
export const login = (username: string, password: string): Promise<User> =>
  call<User>("login", { req: { username, password } });

// ✅ src/features/auth/useLogin.ts
const { mutate } = useMutation({
  mutationFn: ({ username, password }: Credentials) => login(username, password),
  onSuccess: () => queryClient.invalidateQueries({ queryKey: ["me"] }),
  // 不访问任何 token 字段
});
```

## 自动检查

- **强制层**：`block-token-leak.sh` PreToolUse
  - 拦截 `src/**` 内 `access_token` / `refresh_token` 字面量
  - 拦截 `src/**` 内 `localStorage.setItem(... 'token' ...)` 模式
- **审查层**：`security-auditor` agent
- **手动 grep**：完成 PR 前必须执行

```bash
grep -RIn --include='*.{ts,tsx}' -E '(access|refresh)_token' src/
# 应输出空
```

## keyring 契约

- service 固定 `com.agentdesktop.app`
- user 槽位仅 `access_token` / `refresh_token` 两枚
- 加新槽位需 spec 授权 + 在本规则追加章节

## 违反时的后果

P0 安全事件：

1. 立即删除泄露路径
2. 通知用户已发生泄露（即使在 dev 分支）
3. 评估是否需要轮换 token（生产环境必须）

**Why:** token 一旦进 React 进程，即被 DevTools、错误上报、第三方扩展可见。
**How to apply:** 任何「前端需要 X token 字段才能…」「为了方便调试…」——拒绝。换 logging / IPC 透传。