pub mod handlers;
pub mod models;
pub mod seed;
pub mod store;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

pub use store::{ExerciceState, ExerciceStore};

/// Create the store, seed it with mock data, and wrap it in shared state.
pub fn init() -> ExerciceState {
    let store = ExerciceStore::new();
    let count = store.seed(seed::mock_exercices());
    println!("Seeded {} mock exercices", count);
    Arc::new(store)
}

/// Build the router for all /exercices routes.
pub fn router(state: ExerciceState) -> Router {
    Router::new()
        .route("/exercices", get(handlers::list_exercices))
        .route("/exercices", post(handlers::create_exercice))
        .route("/exercices/{code}", get(handlers::get_exercice))
        .route("/exercices/{code}", put(handlers::update_exercice))
        .route("/exercices/{code}", delete(handlers::delete_exercice))
        .with_state(state)
}
