macro_rules! prefix {
    () => {
        "APP"
    };
}

pub const PREFIX: &str = prefix!();
pub const ENVIRONMENT: &str = concat!(prefix!(), "_ENV");
pub const CONFIG_DIR: &str = concat!(prefix!(), "_CONFIG_DIR");
pub const DATABASE_URL: &str = concat!(prefix!(), "_DATABASE_URL");
