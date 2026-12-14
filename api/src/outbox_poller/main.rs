mod bootstrap;

use crate::bootstrap::bootstrap;
use sandbox_api::error::Error;
use sandbox_api::settings::outbox_settings::OutboxSettings;
use sandbox_api::shutdown::shutdown;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let settings = OutboxSettings::load()?;
    tokio::select! {
        result = bootstrap(settings) => result,
        _ = shutdown() => Ok(()),
    }
}
