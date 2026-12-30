use std::io::IsTerminal;

use tracing_core::LevelFilter;
use tracing_subscriber::Layer as _;
use tracing_subscriber::{EnvFilter, fmt};

use crate::observability::BuiltLayer;
use crate::observability::console::LogFormat;

use super::ConsoleConfig;

#[derive(Debug)]
pub struct ConsoleLayer;

impl ConsoleLayer {
    #[must_use]
    pub fn build(config: &ConsoleConfig) -> BuiltLayer {
        let mut filter =
            EnvFilter::default().add_directive(LevelFilter::from(config.level().clone()).into());

        for directive in config.directives() {
            filter = filter.add_directive(directive.clone().into());
        }

        let base = fmt::layer()
            .with_file(cfg!(debug_assertions))
            .with_line_number(cfg!(debug_assertions))
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true);

        let layer = match config.format() {
            LogFormat::Pretty => base
                .with_ansi(std::io::stdout().is_terminal())
                .pretty()
                .with_filter(filter)
                .boxed(),
            LogFormat::Json => base.json().with_filter(filter).boxed(),
        };

        BuiltLayer::new(layer, Vec::new())
    }
}
