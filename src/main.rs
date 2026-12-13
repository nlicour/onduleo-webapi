mod exercices;
mod sessions;

use axum::{routing::get, Router};
use azure_identity::DeveloperToolsCredential;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _credential = DeveloperToolsCredential::new(None)?;
    // let mut config = Config::new();

    // config.host("localhost");
    // config.port(1433);
    // config.authentication(AuthMethod::sql_server("SA", "<YourStrong@Passw0rd>"));
    // config.trust_cert(); 

    // _credential.


    // let token = _credential
    //     .get_token(&["https://database.windows.net/.default"])
    //     .await?;

    let app = Router::new()
        .route("/", get(|| async { "Onduleo API — see /exercices" }))
        .merge(exercices::router(exercices::init()))
        .merge(sessions::router(sessions::init()))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
