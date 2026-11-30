mod error;
mod http;
mod request_log;

use axum::{Router, routing::get};

use crate::app::AppState;

pub(crate) use self::request_log::log_request;

pub(crate) fn router(app: AppState) -> Router {
    Router::new()
        .route("/", get(http::health::get))
        .route("/puzzles/random", get(http::puzzles::random))
        .route(
            "/puzzles/random/{difficulty}",
            get(http::puzzles::by_difficulty),
        )
        // The original route matched the literal braces and returned an error.
        .route("/puzzles/{{id}}", get(http::puzzles::missing_id))
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::not_found)
        .with_state(app)
}

#[cfg(test)]
mod tests;
