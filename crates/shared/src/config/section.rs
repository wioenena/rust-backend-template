use garde::Validate;
use serde::de::DeserializeOwned;

pub trait ConfigSection: DeserializeOwned + Validate<Context = ()> + Send + Sync {
    const NAME: &str;
}
