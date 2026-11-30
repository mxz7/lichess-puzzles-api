use std::collections::BTreeMap;
use std::time::Instant;

use axum::extract::Request;
use axum::http::{HeaderMap, header::COOKIE};
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use super::error::ApiError;

pub(crate) async fn log_request(request: Request, next: Next) -> Response {
    let request_id = Uuid::now_v7();

    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let headers = headers_json(request.headers());

    let started = Instant::now();
    let mut response = next.run(request).await;
    let response_time_ms = started.elapsed().as_micros() as f64 / 1_000.0;

    let status = response.status().as_u16();
    let error = response.extensions_mut().remove::<ApiError>();

    // The level of a tracing event is fixed at compile time, so each level needs its own call.
    macro_rules! log {
        ($level:ident, $message:expr) => {
            tracing::$level!(
                req_id = %request_id,
                req_method = %method,
                req_url = path,
                req_headers = headers,
                res_status = status,
                response_time_ms,
                "{}",
                $message
            )
        };
    }

    match error {
        Some(error) => log!(error, error.0),
        None => log!(info, "Request completed"),
    }

    response
}

/// Tracing fields can't be nested, so the headers are logged as one JSON string.
fn headers_json(headers: &HeaderMap) -> String {
    let mut joined = BTreeMap::<&str, String>::new();

    for (name, value) in headers {
        let value: String = value.as_bytes().iter().copied().map(char::from).collect();
        let separator = if name == COOKIE { "; " } else { ", " };

        joined
            .entry(name.as_str())
            .and_modify(|existing| {
                existing.push_str(separator);
                existing.push_str(&value);
            })
            .or_insert(value);
    }

    serde_json::to_string(&joined).expect("serialize request headers")
}
