use axum::Json;
use crate::models::user::User;


#[utoipa::path(
    get,
    path = "/user",
    tag = "User",
    responses(
        (status = 200, description = "Get user information", body = User)
    )
)]
pub async fn get_user() -> Json<User> {
    let user: User = User {
        id: 1,
        first_name: "Jon".to_string(),
        last_name: "Snow".to_string(),
        email: "jon.snow@example.com".to_string(),
        birth_date: "1990-01-01".to_string(),
        is_active: true,
    };
    Json(user)
}
