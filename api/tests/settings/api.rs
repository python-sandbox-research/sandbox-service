use sandbox_api::settings::api_settings::ApiSettings;
use sandbox_api::settings::database_settings::DatabaseSettings;

#[test]
fn api_and_migrations_start_without_broker_settings_and_validate_bind() {
    let database = [("DATABASE_URL".into(), "postgres://localhost/api".into())];
    let settings: ApiSettings = envy::from_iter(database.clone()).unwrap();
    assert_eq!(settings.api_bind.to_string(), "127.0.0.1:8080");
    let migrations: DatabaseSettings = envy::from_iter(database.clone()).unwrap();
    assert_eq!(migrations.database_url, settings.database_url);

    let settings: ApiSettings = envy::from_iter(
        database
            .clone()
            .into_iter()
            .chain([("API_BIND".into(), "[::1]:9090".into())]),
    )
    .unwrap();
    assert_eq!(settings.api_bind.to_string(), "[::1]:9090");

    for invalid in ["", "127.0.0.1", "127.0.0.1:65536"] {
        let result = envy::from_iter::<_, ApiSettings>(
            database
                .clone()
                .into_iter()
                .chain([("API_BIND".into(), invalid.into())]),
        );
        assert!(result.is_err(), "invalid API_BIND was accepted: {invalid}");
    }
}
