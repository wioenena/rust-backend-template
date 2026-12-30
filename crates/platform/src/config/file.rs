use std::path::PathBuf;

#[derive(Debug)]
pub struct ConfigFile {
    pub(super) path: PathBuf,
    pub(super) required: bool,
}

impl ConfigFile {
    #[must_use]
    pub fn required(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            required: true,
        }
    }

    #[must_use]
    pub fn optional(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            required: false,
        }
    }
}
