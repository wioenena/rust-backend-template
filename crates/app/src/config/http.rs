use std::net::{IpAddr, Ipv4Addr};

use app_shared::config::ConfigSection;
use garde::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct HttpConfig {
    #[garde(dive)]
    server: ServerConfig,
}

impl HttpConfig {
    /// Returns a reference to the server of this [`HttpConfig`].
    #[must_use]
    pub fn server(&self) -> &ServerConfig {
        &self.server
    }
}

impl ConfigSection for HttpConfig {
    const NAME: &str = "http";
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    #[garde(skip)]
    host: IpAddr,
    #[garde(range(min = 1, max = u16::MAX))]
    port: u16,
}

impl ServerConfig {
    /// Returns the host of this [`ServerConfig`].
    #[must_use]
    pub fn host(&self) -> IpAddr {
        self.host
    }

    /// Returns the port of this [`ServerConfig`].
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 3000,
        }
    }
}

impl ConfigSection for ServerConfig {
    const NAME: &str = "http.server";
}
