mod db;
mod exercices;
mod sessions;

use axum::{Router, routing::get};
use azure_core::credentials::TokenCredential;
use azure_identity::{DeveloperToolsCredential, ManagedIdentityCredential};
use db::{AppState, DbState};
use std::sync::Arc;
use tiberius::Config;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // --- Build DB state once at startup ---
    // En local: az login / azd. Sur Azure Container Apps: managed identity
    // (détectée via IDENTITY_ENDPOINT, ou forcée avec AUTH_MODE=managed_identity).
    let use_managed_identity = std::env::var("AUTH_MODE").as_deref() == Ok("managed_identity")
        || std::env::var_os("IDENTITY_ENDPOINT").is_some();
    let credential: Arc<dyn TokenCredential> = if use_managed_identity {
        ManagedIdentityCredential::new(None)?
    } else {
        DeveloperToolsCredential::new(None)?
    };

    let mut config_template = Config::new();
    config_template.host("sql-nova-p-data.database.windows.net");
    config_template.port(1433);
    config_template.database("db-nova-p-data");
    // NOTE: no authentication set here — a fresh token is attached per connection

    let db_state: AppState = Arc::new(DbState::new(credential, config_template).await?);

    // Optional: verify connectivity at startup
    {
        let mut client = db_state.get().await?;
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
        .route("/healthz", get(|| async { "ok" }))
        .merge(exercices::router(exercices::init(), db_state.clone()))
        .merge(sessions::router(sessions::init()))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
