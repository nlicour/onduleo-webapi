mod db;
mod exercices;
mod sessions;

use axum::{Router, routing::get};
use azure_core::credentials::TokenCredential;
use azure_identity::{DeveloperToolsCredential, ManagedIdentityCredential};
use db::{AppState, DbState, SQL_SCOPE};
use std::sync::Arc;
use tiberius::Config;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Logs sur stdout (collectés par Azure Container Apps). Niveau piloté par
    // RUST_LOG, défaut "info,tower_http=info".
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    // --- Build DB state once at startup ---
    // Authentification : managed identity d'abord (Azure Container Apps, via IMDS —
    // fonctionne même dans une image scratch sans /bin/sh), repli sur les outils
    // développeur en local (az login / azd). AUTH_MODE=managed_identity|dev pour forcer.
    let credential: Arc<dyn TokenCredential> = match std::env::var("AUTH_MODE").as_deref() {
        Ok("managed_identity") => {
            tracing::info!("authentification : managed identity (forcé)");
            ManagedIdentityCredential::new(None)?
        }
        Ok("dev") => {
            tracing::info!("authentification : developer tools (forcé)");
            DeveloperToolsCredential::new(None)?
        }
        _ => {
            let msi = ManagedIdentityCredential::new(None)?;
            match msi.get_token(&[SQL_SCOPE], None).await {
                Ok(_) => {
                    tracing::info!("authentification : managed identity (détectée)");
                    msi
                }
                Err(e) => {
                    tracing::warn!(
                        error = %e,
                        "managed identity indisponible, repli sur developer tools (az login / azd)"
                    );
                    DeveloperToolsCredential::new(None)?
                }
            }
        }
    };

    let mut config_template = Config::new();
    config_template.host("sql-nova-p-data.database.windows.net");
    config_template.port(1433);
    config_template.database("db-nova-p-data");
    // NOTE: no authentication set here — a fresh token is attached per connection

    let db_state: AppState = Arc::new(DbState::new(credential, config_template).await?);

    // // Optional: verify connectivity at startup
    // {
    //     let mut client = db_state.get().await?;
    //     let stream = client
    //         .query("SELECT @@VERSION, SYSDATETIME()", &[])
    //         .await?;
    //     let rows = stream.into_first_result().await?;
    //     for row in &rows {
    //         let version: &str = row.get(0).unwrap_or_default();
    //         tracing::info!(version, "connecté à Azure SQL");
    //     }
    // }

    let app = Router::new()
        .route("/", get(|| async { "Onduleo API — see /exercices" }))
        .route("/healthz", get(|| async { "ok" }))
        .merge(exercices::router(exercices::init(), db_state.clone()))
        .merge(sessions::router(sessions::init()))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    // Azure Container Apps injecte PORT (target-port) ; repli 3000 en local.
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!(port, "listening on 0.0.0.0:{port}");
    axum::serve(listener, app).await?;
    Ok(())
}
