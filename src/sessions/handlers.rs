use axum::{Json, extract::State};

use crate::sessions::SessionState;

use super::models::Session;

pub async fn list_sessions(State(state): State<SessionState>) -> Json<Vec<Session>> {
    Json(state.list())
}
