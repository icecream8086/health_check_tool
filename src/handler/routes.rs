use std::sync::Arc;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json,
};
use tokio::sync::RwLock;

use crate::state::AppState;

pub fn router(state: Arc<RwLock<AppState>>) -> axum::Router {
    axum::Router::new()
        .route("/health", get(health_json))
        .route("/health/bool", get(health_bool))
        .route("/status", get(status))
        .with_state(state)
}

async fn health_json(State(app): State<Arc<RwLock<AppState>>>) -> impl IntoResponse {
    let state = app.read().await;
    (StatusCode::OK, Json(state.clone()))
}

async fn health_bool(State(app): State<Arc<RwLock<AppState>>>) -> impl IntoResponse {
    let state = app.read().await;
    if state.healthy {
        (StatusCode::OK, "true")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "false")
    }
}

async fn status(State(app): State<Arc<RwLock<AppState>>>) -> Response {
    let state = app.read().await;
    if state.healthy {
        (StatusCode::OK, "HEALTHY\n").into_response()
    } else {
        let mut msg = String::from("UNHEALTHY");
        for p in &state.pipes {
            let val = p.value.as_deref().unwrap_or("?");
            msg.push_str(&format!(
                "\n  pipe {} = {} (healthy_if={:?})",
                p.path, val, p.healthy_values
            ));
        }
        for s in &state.scripts {
            let out = s.last_output.as_deref().unwrap_or("?");
            msg.push_str(&format!("\n  script {} = {}", s.path, out));
        }
        msg.push('\n');
        (StatusCode::SERVICE_UNAVAILABLE, msg).into_response()
    }
}
