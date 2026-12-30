use tracing_subscriber::{Layer, Registry};

pub type BoxLayer = Box<dyn Layer<Registry> + Send + Sync>;

pub type BoxGuard = Box<dyn Send>;

pub struct BuiltLayer {
    layer: BoxLayer,
    guards: Vec<BoxGuard>,
}

impl BuiltLayer {
    #[must_use]
    pub fn new(layer: BoxLayer, guards: Vec<BoxGuard>) -> Self {
        Self { layer, guards }
    }

    #[must_use]
    pub fn into_parts(self) -> (BoxLayer, Vec<BoxGuard>) {
        (self.layer, self.guards)
    }
}

impl std::fmt::Debug for BuiltLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BuiltLayer")
            .field("guards", &self.guards.len())
            .finish_non_exhaustive()
    }
}
