#[path = "mod.rs"]
mod migrations;

use crate::migrations::migrator::Migrator;
use sandbox_api::error::Error;
use sandbox_api::executions::infrastructure::db::connect::connect;
use sandbox_api::settings::database_settings::DatabaseSettings;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let settings = DatabaseSettings::load()?;
    let db = connect(&settings.database_url).await?;
    Migrator::apply(&db).await?;
    db.close().await?;
    println!("Database migrations completed");
    Ok(())
}
