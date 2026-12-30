use std::str::FromStr;

use serde::Deserialize;
use tracing_subscriber::filter::{Directive, ParseError};

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct LogDirective {
    directive: Directive,
}

impl From<Directive> for LogDirective {
    fn from(value: Directive) -> Self {
        Self { directive: value }
    }
}

impl From<LogDirective> for Directive {
    fn from(value: LogDirective) -> Self {
        value.directive
    }
}

impl TryFrom<String> for LogDirective {
    type Error = ParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Directive::from_str(&value).map(Self::from)
    }
}
