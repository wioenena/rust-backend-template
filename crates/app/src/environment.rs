use std::str::FromStr;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unknown value: `{0}`, expected `dev` or `prod`")]
    Invalid(String),
}

#[derive(Debug, Clone, Copy, strum::Display)]
#[strum(serialize_all = "lowercase")]
#[derive(Default)]
pub enum AppEnvironment {
    #[default]
    Dev,
    Prod,
}

impl AppEnvironment {
    /// Returns the is dev of this [`AppEnvironment`].
    #[must_use]
    pub const fn is_dev(&self) -> bool {
        matches!(self, Self::Dev)
    }

    /// Returns the is prod of this [`AppEnvironment`].
    #[must_use]
    pub const fn is_prod(&self) -> bool {
        matches!(self, Self::Prod)
    }
}

impl FromStr for AppEnvironment {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lowercase = s.to_lowercase();
        match lowercase.as_str() {
            "dev" => Ok(Self::Dev),
            "prod" => Ok(Self::Prod),
            _ => Err(Error::Invalid(s.to_owned())),
        }
    }
}
