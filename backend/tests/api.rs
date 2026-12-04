use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn send(app: &axum::Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

fn post(json: &str) -> Request<Body> {
    Request::post("/api/transactions")
        .header("content-type", "application/json")
        .body(Body::from(json.to_string()))
        .unwrap()
}

#[tokio::test]
async fn health_ok() {
    let app = ledger_api::router();
    let (s, b) = send(&app, Request::get("/health").body(Body::empty()).unwrap()).await;
    assert_eq!(s, StatusCode::OK);
    assert!(b.contains("\"ok\""));
}

#[tokio::test]
async fn create_then_fetch() {
    let app = ledger_api::router();
    let (s, _) = send(
        &app,
        post(r#"{"merchant":"Indomaret","amount_idr":-25000}"#),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, b) = send(
        &app,
        Request::get("/api/transactions/1")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(b.contains("Indomaret"));
}

#[tokio::test]
async fn rejects_invalid_and_missing() {
    let app = ledger_api::router();
    let (s, _) = send(&app, post(r#"{"merchant":" ","amount_idr":5}"#)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = send(
        &app,
        Request::get("/api/transactions/99")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn metrics_count_requests_and_errors() {
    let app = ledger_api::router();
    let _ = send(
        &app,
        Request::get("/api/transactions/9")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    let (_, b) = send(&app, Request::get("/metrics").body(Body::empty()).unwrap()).await;
    assert!(b.contains("ledger_http_errors_total 1"));
}
