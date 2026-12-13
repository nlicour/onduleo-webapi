pub mod handlers;
pub mod models;
pub mod seed;
pub mod store;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

use crate::db::AppState;

pub use store::{ExerciceState, ExerciceStore};

/// Combined state for the exercices module: in-memory store + DB access.
#[derive(Clone)]
pub struct ExerciceAppState {
    pub store: ExerciceState,
    pub db: AppState,
}

/// Create the store, seed it with mock data, and wrap it in shared state.
pub fn init() -> ExerciceState {
    let store = ExerciceStore::new();
    let count = store.seed(seed::mock_exercices());
    tracing::info!(count, "seeded mock exercices");
    Arc::new(store)
}

/// Build the router for all /exercices routes.
pub fn router(store: ExerciceState, db: AppState) -> Router {
    let state = ExerciceAppState { store, db };
    Router::new()
        .route("/exercices", get(handlers::list_exercices))
        .route("/exercices", post(handlers::create_exercice))
        .route("/exercices/{code}", get(handlers::get_exercice))
        .route("/exercices/{code}", put(handlers::update_exercice))
        .route("/exercices/{code}", delete(handlers::delete_exercice))
        .with_state(state)
}
