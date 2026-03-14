use axum;
use std::time::Instant;

pub async fn timing_middleware(
    request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::http::Response<axum::body::Body> {
    let start = Instant::now();
    let response = next.run(request).await;
    let duration = start.elapsed();
    println!("Request took {:?}", duration);

    response
}