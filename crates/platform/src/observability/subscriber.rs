use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use super::{BoxGuard, BoxLayer, BuiltLayer, Error};

#[must_use = "dropping this may lose buffered logs"]
pub struct Observability {
    guards: Vec<BoxGuard>,
}

impl Observability {
    pub fn init(builded_layers: Vec<BuiltLayer>) -> Result<Self, Error> {
        let (layers, guards): (Vec<BoxLayer>, Vec<Vec<BoxGuard>>) = builded_layers
            .into_iter()
            .map(BuiltLayer::into_parts)
            .unzip();

        tracing_subscriber::registry()
            .with(layers)
            .try_init()
            .map_err(|source| Error::TryInit {
                source: Box::new(source),
            })?;

        Ok(Self {
            guards: guards.into_iter().flatten().collect(),
        })
    }
}

impl std::fmt::Debug for Observability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Observability")
            .field("guards", &self.guards.len())
            .finish()
    }
}
