use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, Method, Response, Url};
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

    /// Build and send a request. If 401, refresh once and retry.
    /// The caller passes method + url + optional body; the function attaches
    /// Bearer auth and handles retry transparently.
    pub async fn execute(
        &self,
        method: Method,
        url: Url,
        body: Option<reqwest::Body>,
    ) -> AppResult<Response> {
        let access = self.current_access_token().await;

        // reqwest::Body is not Clone; if the caller supplies a body, we have
        // to move it into the first request and rebuild for the retry.
        // For GET/HEAD (body = None) the retry is just a fresh request.
        let mut first = self.inner.request(method.clone(), url.clone());
        if let Some(b) = body {
            first = first.body(b);
        }
        if let Some(token) = &access {
            first = first.bearer_auth(token);
        }
        let resp = first
            .send()
            .await
            .map_err(|e| AppError::Network(e.to_string()))?;

        if resp.status() != reqwest::StatusCode::UNAUTHORIZED {
            return Ok(resp);
        }

        // 401: refresh and retry once. Body was already consumed by the
        // first attempt; for safe retry, callers should pass None for
        // non-idempotent operations. (Stage B is GET-only.)
        tracing::info!("http: 401 received, attempting token refresh");
        let refresh_token = self
            .tokens
            .lock()
            .await
            .as_ref()
            .map(|t| t.refresh_token.clone())
            .ok_or_else(|| {
                AppError::Auth("401 received but no refresh_token in cache".to_string())
            })?;

        let new_pair = (self.refresh)(refresh_token)
            .await
            .map_err(|e| AppError::Auth(format!("refresh join: {e}")))??;
        self.set_tokens(new_pair.clone()).await?;

        let retry = self
            .inner
            .request(method, url)
            .bearer_auth(&new_pair.access_token);
        let retry_resp = retry
            .send()
            .await
            .map_err(|e| AppError::Network(e.to_string()))?;
        Ok(retry_resp)
    }

    async fn current_access_token(&self) -> Option<String> {
        self.tokens
            .lock()
            .await
            .as_ref()
            .map(|t| t.access_token.clone())
    }
}
