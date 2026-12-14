use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Deserialize)]
pub struct ApiSettings {
    pub database_url: String,
    #[serde(default = "ApiSettings::default_bind")]
    pub api_bind: SocketAddr,
}

impl ApiSettings {
    pub fn load() -> Result<Self, envy::Error> {
        envy::from_env()
    }

    fn default_bind() -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], 8080))
    }
}
