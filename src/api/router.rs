use axum::{Router, routing::get};

use crate::app::AppState;

use super::{error, http};

pub(crate) fn router(app: AppState) -> Router {
    Router::new()
        .route("/", get(http::health::get))
        .route("/puzzles/random", get(http::puzzles::random))
        .route(
            "/puzzles/random/{difficulty}",
            get(http::puzzles::by_difficulty),
        )
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::not_found)
        .with_state(app)
}
