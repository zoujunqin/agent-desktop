use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, Request, Response};
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::services::secrets::{self, TokenPair};

/// Refresh callback: takes the current refresh_token, returns a JoinHandle
/// that resolves to a new TokenPair on success. Provided by the caller so
/// http_client stays decoupled from the secrets module beyond the read/write
/// helpers (avoids a cycle: http_client -> auth command -> http_client).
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
            .map_err(|e| AppError::Network(e.to_string()))?;

        // Hydrate token cache from keyring on startup so the first request
        // can attach Bearer auth without a separate login round-trip.
        let tokens = secrets::load_tokens()?;

        Ok(Self {
            inner,
            tokens: Arc::new(Mutex::new(tokens)),
            refresh,
        })
    }

    pub async fn set_tokens(&self, tokens: TokenPair) -> AppResult<()> {
        secrets::save_tokens(&tokens)?;
        *self.tokens.lock().await = Some(tokens);
        Ok(())
    }

    pub async fn clear_tokens(&self) -> AppResult<()> {
        secrets::clear_tokens()?;
        *self.tokens.lock().await = None;
        Ok(())
    }

    /// Borrow the underlying reqwest client (for SSE that needs direct stream
    /// access, not retry-aware send).
    pub fn inner(&self) -> &Client {
        &self.inner
    }

    /// Send a request. If 401 and a refresh callback is available, refresh
    /// once and retry the original request. The caller is responsible for
    /// constructing a request that is safe to retry (i.e. side-effect-free,
    /// or idempotent).
    pub async fn send(&self, mut req: Request) -> AppResult<Response> {
        let access = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.access_token.clone())
        };
        if let Some(token) = &access {
            req = req.bearer_auth(token);
        }

        let resp = self.inner.execute(req.try_clone().ok_or_else(|| {
            AppError::Internal("request body not cloneable; build via execute_parts".to_string())
        })?).await?;

        if resp.status() != reqwest::StatusCode::UNAUTHORIZED {
            return Ok(resp);
        }

        // 401: refresh and retry once.
        tracing::info!("http: 401 received, attempting token refresh");
        let refresh_token = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.refresh_token.clone())
        };
        let refresh_token = refresh_token.ok_or_else(|| {
            AppError::Auth("401 received but no refresh_token in cache".to_string())
        })?;

        let new_pair = (self.refresh)(refresh_token)
            .await
            .map_err(|e| AppError::Auth(format!("refresh join: {e}")))??;
        self.set_tokens(new_pair.clone()).await?;

        let retry = req.bearer_auth(&new_pair.access_token);
        let retry_resp = self.inner.execute(retry).await?;
        Ok(retry_resp)
    }

    /// Build and send a request from primitive parts (works around
    /// reqwest::Request body-not-cloneable constraint when caller doesn't
    /// already have a Request object). Same auth/retry behavior as `send`.
    pub async fn execute(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<reqwest::Body>,
    ) -> AppResult<Response> {
        let access = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.access_token.clone())
        };

        let mut builder = self
            .inner
            .request(method.clone(), url.clone())
            .bearer_auth(access.as_deref().unwrap_or(""));
        if let Some(b) = body {
            builder = builder.body(b);
        }
        let resp = builder.send().await?;

        if resp.status() != reqwest::StatusCode::UNAUTHORIZED {
            return Ok(resp);
        }

        let refresh_token = {
            let guard = self.tokens.lock().await;
            guard.as_ref().map(|t| t.refresh_token.clone())
        };
        let refresh_token = refresh_token.ok_or_else(|| {
            AppError::Auth("401 received but no refresh_token in cache".to_string())
        })?;

        let new_pair = (self.refresh)(refresh_token)
            .await
            .map_err(|e| AppError::Auth(format!("refresh join: {e}")))??;
        self.set_tokens(new_pair.clone()).await?;

        let retry_resp = self
            .inner
            .request(method, url)
            .bearer_auth(&new_pair.access_token)
            .send()
            .await?;
        Ok(retry_resp)
    }
}
