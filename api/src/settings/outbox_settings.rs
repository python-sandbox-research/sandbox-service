use serde::Deserialize;

#[derive(Deserialize)]
pub struct OutboxSettings {
    pub database_url: String,
    pub amqp_url: String,
    pub execution_queue: String,
}

impl OutboxSettings {
    pub fn load() -> Result<Self, envy::Error> {
        envy::from_env()
    }
}
