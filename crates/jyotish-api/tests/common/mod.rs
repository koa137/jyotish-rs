//! Helpers shared by the API's integration tests.
#![allow(dead_code)]

use axum::body::Body;
use axum::http::{Request, Response};
use http_body_util::BodyExt;
use jyotish_api::{app, Config};
use serde_json::{json, Value};
use tower::ServiceExt;

/// Albert Einstein, Ulm, 14 March 1879 11:30 (all options default).
pub fn einstein() -> Value {
    json!({
        "year": 1879, "month": 3, "day": 14, "hour": 11, "minute": 30, "second": 0,
        "timezone": "Europe/Berlin", "latitude": 48.3984, "longitude": 9.9916
    })
}

/// The same birth as the service's input type.
pub fn einstein_input() -> jyotish_service::BirthInput {
    serde_json::from_value(einstein()).unwrap()
}

/// Send one request to a fresh app; returns the response.
pub async fn send(config: Config, req: Request<Body>) -> Response<Body> {
    app(config).oneshot(req).await.unwrap()
}

pub fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

pub fn post(path: &str, body: &Value) -> Request<Body> {
    Request::post(path).header("content-type", "application/json").body(Body::from(body.to_string())).unwrap()
}

/// A response's status and JSON body.
pub async fn json_of(res: Response<Body>) -> (u16, Value) {
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

pub async fn call(path: &str, body: &Value) -> (u16, Value) {
    json_of(send(Config::default(), post(path, body)).await).await
}
