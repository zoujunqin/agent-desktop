use std::collections::HashMap;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    pub envs: HashMap<Environment, EnvConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut envs = HashMap::new();
        envs.insert(
            Environment::Dev,
            EnvConfig {
                api_base_url: "http://localhost:8080".to_string(),
            },
        );
        envs.insert(
            Environment::Staging,
            EnvConfig {
                api_base_url: "https://api-staging.example.com".to_string(),
            },
        );
        envs.insert(
            Environment::Prod,
            EnvConfig {
                api_base_url: "https://api.example.com".to_string(),
            },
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
        Self {
            config,
            active: RwLock::new(active),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_env_starts_at_default() {
        let state = ConfigState::new(AppConfig::default());
        assert_eq!(state.active_env(), Environment::Dev);
        assert_eq!(
            state.active_base_url().unwrap(),
            "http://localhost:8080"
        );
    }

    #[test]
    fn switch_env_changes_active() {
        let state = ConfigState::new(AppConfig::default());
        state.switch_env(Environment::Staging).unwrap();
        assert_eq!(state.active_env(), Environment::Staging);
        assert_eq!(
            state.active_base_url().unwrap(),
            "https://api-staging.example.com"
        );
    }

    #[test]
    fn switch_unknown_env_fails() {
        let mut cfg = AppConfig::default();
        cfg.envs.remove(&Environment::Staging);
        let state = ConfigState::new(cfg);
        assert!(state.switch_env(Environment::Staging).is_err());
    }
}
