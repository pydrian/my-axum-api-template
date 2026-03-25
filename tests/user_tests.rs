use axum::{body::Body, http::{Request, StatusCode}};
use tower::ServiceExt;
use serde::Deserialize;

use server::app::create_app;

#[derive(Deserialize, Debug, PartialEq)]
struct User {
    id: u32,
    first_name: String,
    last_name: String,
    email: String,
    birth_date: String,
    is_active: bool,
}

#[tokio::test]
async fn test_get_user_endpoint() {
    let app = create_app();

    let request = Request::builder()
        .uri("/user")
        .method("GET")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    let user: User = serde_json::from_slice(&body_bytes).unwrap();

    let expected_user = User {
        id: 1,
        first_name: "Jon".to_string(),
        last_name: "Snow".to_string(),
        email: "jon.snow@example.com".to_string(),
        birth_date: "1990-01-01".to_string(),
        is_active: true,
    };

    assert_eq!(user, expected_user);
}
