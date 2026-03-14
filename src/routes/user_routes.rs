use axum::{routing::get, Router};
use crate::handlers::user_handler::get_user;

pub fn routes() -> Router {
    Router::new().route("/user", get(get_user))
}
