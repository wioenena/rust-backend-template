use app_shared::config::ConfigSection;
use config::{Config, ConfigError, File};

use super::{ConfigFile, Error};

pub struct ConfigLoader {
    source: Config,
}

impl ConfigLoader {
    pub fn load<F>(files: F) -> Result<Self, Error>
    where
        F: IntoIterator<Item = ConfigFile>,
    {
        let mut builder = Config::builder();

        for file in files {
            builder = builder.add_source(File::from(file.path).required(file.required));
        }

        let source = builder.build().map_err(|source| Error::Load {
            source: Box::new(source),
        })?;

        Ok(Self { source })
    }

    pub fn section<T>(&self) -> Result<T, Error>
    where
        T: ConfigSection,
    {
        let value: T = self.source.get(T::NAME).map_err(|source| Error::Section {
            section: T::NAME,
            source: Box::new(source),
        })?;

        value.validate().map_err(|report| Error::Validation {
            section: T::NAME,
            report: Box::new(report),
        })?;

        Ok(value)
    }

    pub fn optional_section<T>(&self) -> Result<Option<T>, Error>
    where
        T: ConfigSection,
    {
        let value = match self.source.get::<T>(T::NAME) {
            Ok(value) => value,
            Err(ConfigError::NotFound(_)) => return Ok(None),
            Err(source) => {
                return Err(Error::Section {
                    section: T::NAME,
                    source: Box::new(source),
                });
            }
        };

        value.validate().map_err(|report| Error::Validation {
            section: T::NAME,
            report: Box::new(report),
        })?;

        Ok(Some(value))
    }
}

impl std::fmt::Debug for ConfigLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigLoader").finish_non_exhaustive()
    }
}
