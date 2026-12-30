use std::str::FromStr;

use serde::Deserialize;
use tracing_core::metadata::LevelFilter;
use tracing_core::metadata::ParseLevelFilterError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("log level must not be empty")]
    Empty,
    #[error("invalid log level `{value}`: {reason}")]
    Invalid {
        value: String,
        reason: ParseLevelFilterError,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct LogLevel {
    filter: LevelFilter,
}

impl From<LevelFilter> for LogLevel {
    fn from(value: LevelFilter) -> Self {
        Self { filter: value }
    }
}

impl From<LogLevel> for LevelFilter {
    fn from(value: LogLevel) -> Self {
        value.filter
    }
}

impl TryFrom<String> for LogLevel {
    type Error = Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(Error::Empty);
        }

        match LevelFilter::from_str(&value) {
            Ok(filter) => Ok(Self { filter }),
            Err(reason) => Err(Error::Invalid { value, reason }),
        }
    }
}
