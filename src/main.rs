mod db;
mod exercices;
mod sessions;

use axum::{Router, routing::get};
use azure_identity::DeveloperToolsCredential;
use db::{AppState, DbState};
use std::sync::Arc;
use tiberius::Config;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // --- Build DB state once at startup ---
    let credential = DeveloperToolsCredential::new(None)?;

    let mut config_template = Config::new();
    config_template.host("sql-nova-p-data.database.windows.net");
    config_template.port(1433);
    config_template.database("db-nova-p-data");
    // NOTE: no authentication set here — a fresh token is attached per connection

    let db_state: AppState = Arc::new(DbState::new(credential, config_template));

    // Optional: verify connectivity at startup
    {
        let mut client = db_state.connect().await?;
        let stream = client
            .query("SELECT @@VERSION, SYSDATETIME()", &[])
            .await?;
        let rows = stream.into_first_result().await?;
        for row in &rows {
            let version: &str = row.get(0).unwrap_or_default();
            println!("Connecté à : {version}");
        }
    }

    let app = Router::new()
        .route("/", get(|| async { "Onduleo API — see /exercices" }))
        .merge(exercices::router(exercices::init()))
        .merge(sessions::router(sessions::init()))
        .layer(CorsLayer::permissive());
    // NOTE: db_state is available here — pass it into module routers
    // (e.g. exercices::router(state, db_state.clone())) when handlers
    // need DB access. Top-level .with_state() can't be used because
    // the merged routers already resolved their own state.

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
