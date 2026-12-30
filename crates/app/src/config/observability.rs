use app_platform::observability::console::ConsoleConfig;
use app_platform::observability::file::FileConfig;
use app_shared::config::ConfigSection;
use garde::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ObservabilityConfig {
    #[garde(dive)]
    console: Option<ConsoleConfig>,
    #[garde(dive)]
    file: Option<FileConfig>,
}

impl ObservabilityConfig {
    #[must_use]
    pub fn console(&self) -> Option<&ConsoleConfig> {
        self.console.as_ref()
    }

    #[must_use]
    pub fn file(&self) -> Option<&FileConfig> {
        self.file.as_ref()
    }
}

impl ConfigSection for ObservabilityConfig {
    const NAME: &str = "observability";
}
