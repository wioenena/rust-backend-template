use std::path::Path;

use app_platform::config::{ConfigFile, ConfigLoader, Error};

use crate::environment::AppEnvironment;

use super::http::HttpConfig;
use super::observability::ObservabilityConfig;

#[derive(Debug)]
pub struct AppConfig {
    env: AppEnvironment,
    http: Option<HttpConfig>,
    observability: Option<ObservabilityConfig>,
}

impl AppConfig {
    pub fn load(env: AppEnvironment, dir: &Path) -> Result<Self, Error> {
        let mut files = vec![ConfigFile::required(dir.join("default.yml"))];

        match env {
            AppEnvironment::Dev => {
                files.push(ConfigFile::optional(dir.join("dev.yml")));
                files.push(ConfigFile::optional(dir.join("local.yml")));
            }
            AppEnvironment::Prod => {
                files.push(ConfigFile::required(dir.join("prod.yml")));
            }
        }

        let loader = ConfigLoader::load(files)?;

        Ok(Self {
            env,
            http: loader.optional_section()?,
            observability: loader.optional_section()?,
        })
    }

    /// Returns the env of this [`AppConfig`].
    #[must_use]
    pub fn env(&self) -> AppEnvironment {
        self.env
    }

    /// Returns a reference to the http of this [`AppConfig`].
    #[must_use]
    pub fn http(&self) -> Option<&HttpConfig> {
        self.http.as_ref()
    }

    /// Returns a reference to the observability of this [`AppConfig`].
    #[must_use]
    pub fn observability(&self) -> Option<&ObservabilityConfig> {
        self.observability.as_ref()
    }
}
