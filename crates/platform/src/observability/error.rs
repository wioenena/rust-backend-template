use app_shared::error::BoxedError;
use tracing_subscriber::util::TryInitError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot initialize observability")]
    TryInit {
        #[source]
        source: Box<TryInitError>,
    },
    #[error("cannot build `{name}` layer")]
    Build {
        name: &'static str,
        #[source]
        source: BoxedError,
    },
}

impl Error {
    pub fn build(name: &'static str, source: impl Into<BoxedError>) -> Self {
        Self::Build {
            name,
            source: source.into(),
        }
    }
}
