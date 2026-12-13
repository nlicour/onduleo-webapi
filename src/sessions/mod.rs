pub mod handlers;
pub mod models;
pub mod store;
mod seed;

use axum::{routing::get, Router};
use std::sync::Arc;

pub use store::{SessionState, SessionStore};

/// Create the session store wrapped in shared state.
pub fn init() -> SessionState {
    let store = SessionStore::new();
    let count = store.seed(seed::mock_sessions());
    tracing::info!(count, "seeded mock sessions");

    Arc::new(store)
}

/// Build the router for all /sessions routes.
pub fn router(state: SessionState) -> Router {
    Router::new()
        .route("/sessions", get(handlers::list_sessions))
        .with_state(state)
}
