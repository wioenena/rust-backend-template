use std::collections::HashMap;
use std::env;
use std::str::FromStr;

use app_shared::error::BoxedError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("missing environment variable `{key}`")]
    Missing { key: &'static str },
    #[error("environment variable `{key}` is empty")]
    Empty { key: &'static str },
    #[error("invalid environment variable `{key}`")]
    Invalid {
        key: &'static str,
        #[source]
        source: BoxedError,
    },
}

pub struct Environment {
    values: HashMap<String, String>,
}

impl Environment {
    #[must_use]
    pub fn load() -> Self {
        let values = env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();

        Self { values }
    }

    pub fn get<T>(&self, key: &'static str) -> Result<T, Error>
    where
        T: FromStr<Err: Into<BoxedError>>,
    {
        let value = self.values.get(key).ok_or(Error::Missing { key })?;

        if value.trim().is_empty() {
            return Err(Error::Empty { key });
        }

        value.parse().map_err(|source: T::Err| Error::Invalid {
            key,
            source: source.into(),
        })
    }
}

impl std::fmt::Debug for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Environment").finish_non_exhaustive()
    }
}
