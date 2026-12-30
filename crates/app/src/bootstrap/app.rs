use anyhow::Context;
use app_platform::environment::Environment;
use app_platform::observability::console::ConsoleLayer;
use app_platform::observability::{self, Observability};
use sea_orm::prelude::DatabaseConnection;
use sea_orm::{ConnectOptions, Database};

use crate::cli::Args;
use crate::config::{AppConfig, ObservabilityConfig};
use crate::env_vars;

#[derive(Debug)]
pub struct App {
    env: Environment,
    config: AppConfig,
    _observability: Observability,
}

impl App {
    pub fn init(args: &Args) -> anyhow::Result<Self> {
        let env = Environment::load();
        let config = AppConfig::load(env.get(env_vars::ENVIRONMENT)?, args.config_dir())?;
        let observability = Self::init_observability(config.observability())?;

        Ok(Self {
            env,
            config,
            _observability: observability,
        })
    }

    pub async fn connect_database(&self) -> anyhow::Result<DatabaseConnection> {
        let url: String = self.env.get(env_vars::DATABASE_URL)?;
        let mut options = ConnectOptions::new(url);
        options.sqlx_logging(false);

        Database::connect(options)
            .await
            .context("failed to connect to database")
    }

    /// Returns a reference to the env of this [`App`].
    #[must_use]
    pub fn env(&self) -> &Environment {
        &self.env
    }

    /// Returns a reference to the config of this [`App`].
    #[must_use]
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    fn init_observability(
        config: Option<&ObservabilityConfig>,
    ) -> Result<Observability, observability::Error> {
        let mut layers = Vec::new();

        if let Some(console) = config.and_then(ObservabilityConfig::console) {
            layers.push(ConsoleLayer::build(console));
        }

        Observability::init(layers)
    }
}
