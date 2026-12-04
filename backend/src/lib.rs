use axum::{
    extract::{Path, State},
    http::StatusCode,
    middleware::{self, Next},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Transaction {
    pub id: u64,
    pub merchant: String,
    /// Amount in rupiah, whole numbers only.
    pub amount_idr: i64,
}

#[derive(Deserialize)]
pub struct NewTransaction {
    pub merchant: String,
    pub amount_idr: i64,
}

#[derive(Default)]
pub struct Inner {
    pub items: Mutex<Vec<Transaction>>,
    pub next_id: AtomicU64,
    pub requests_total: AtomicU64,
    pub errors_total: AtomicU64,
}

pub type App = Arc<Inner>;

pub fn router() -> Router {
    let state: App = Arc::new(Inner::default());
    Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics))
        .route("/api/transactions", get(list).post(create))
        .route("/api/transactions/:id", get(get_one))
        .layer(middleware::from_fn_with_state(state.clone(), count))
        .with_state(state)
}

async fn count(
    State(app): State<App>,
    req: axum::extract::Request,
    next: Next,
) -> impl IntoResponse {
    app.requests_total.fetch_add(1, Ordering::Relaxed);
    let res = next.run(req).await;
    if res.status().is_server_error() || res.status().is_client_error() {
        app.errors_total.fetch_add(1, Ordering::Relaxed);
    }
    res
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn metrics(State(app): State<App>) -> impl IntoResponse {
    let n = app.items.lock().unwrap().len();
    let body = format!(
        "# HELP ledger_http_requests_total Total HTTP requests.\n# TYPE ledger_http_requests_total counter\nledger_http_requests_total {}\n\
         # HELP ledger_http_errors_total Responses with 4xx or 5xx status.\n# TYPE ledger_http_errors_total counter\nledger_http_errors_total {}\n\
         # HELP ledger_transactions Stored transactions.\n# TYPE ledger_transactions gauge\nledger_transactions {}\n",
        app.requests_total.load(Ordering::Relaxed),
        app.errors_total.load(Ordering::Relaxed),
        n
    );
    ([("content-type", "text/plain; version=0.0.4")], body)
}

async fn list(State(app): State<App>) -> Json<Vec<Transaction>> {
    Json(app.items.lock().unwrap().clone())
}

async fn get_one(
    State(app): State<App>,
    Path(id): Path<u64>,
) -> Result<Json<Transaction>, StatusCode> {
    app.items
        .lock()
        .unwrap()
        .iter()
        .find(|t| t.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn create(
    State(app): State<App>,
    Json(new): Json<NewTransaction>,
) -> Result<(StatusCode, Json<Transaction>), (StatusCode, &'static str)> {
    if new.merchant.trim().is_empty() {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "merchant is required"));
    }
    if new.amount_idr == 0 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "amount_idr must not be zero",
        ));
    }
    let id = app.next_id.fetch_add(1, Ordering::Relaxed) + 1;
    let t = Transaction {
        id,
        merchant: new.merchant,
        amount_idr: new.amount_idr,
    };
    app.items.lock().unwrap().push(t.clone());
    Ok((StatusCode::CREATED, Json(t)))
}
