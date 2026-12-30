use garde::Validate;
use serde::Deserialize;

use crate::observability::{LogDirective, LogLevel};

use super::LogFormat;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
#[garde(allow_unvalidated)]
pub struct ConsoleConfig {
    level: LogLevel,
    #[serde(default)]
    directives: Vec<LogDirective>,
    format: LogFormat,
}

impl ConsoleConfig {
    /// Returns a reference to the level of this [`ConsoleConfig`].
    #[must_use]
    pub fn level(&self) -> &LogLevel {
        &self.level
    }

    /// Returns a reference to the directives of this [`ConsoleConfig`].
    #[must_use]
    pub fn directives(&self) -> &[LogDirective] {
        &self.directives
    }

    /// Returns the format of this [`ConsoleConfig`].
    #[must_use]
    pub fn format(&self) -> LogFormat {
        self.format
    }
}
