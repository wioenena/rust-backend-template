use config::ConfigError;
use garde::Report;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to load config")]
    Load {
        #[source]
        source: Box<ConfigError>,
    },
    #[error("invalid config section `{section}`")]
    Section {
        section: &'static str,
        #[source]
        source: Box<ConfigError>,
    },
    #[error("`{section}` is invalid")]
    Validation {
        section: &'static str,
        #[source]
        report: Box<Report>,
    },
}
