use axum::Router;
use utoipa_swagger_ui::SwaggerUi;
use utoipa::OpenApi;

use crate::routes::user_routes;
use crate::docs::api_doc::ApiDoc;
use crate::middlewares::timing_middleware;


pub fn create_app() -> Router {
    Router::new()
        .merge(user_routes::routes())
        .merge(
            SwaggerUi::new("/docs")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        )
        .layer(axum::middleware::from_fn(timing_middleware))
}
