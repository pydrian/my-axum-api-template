use utoipa::OpenApi;

use crate::models::user::User;
use crate::handlers::user_handler::__path_get_user;

#[derive(OpenApi)]
#[openapi(
    paths(get_user),
    components(schemas(User)),
    tags(
        (name = "User", description = "Operations related to users")
    )
)]
pub struct ApiDoc;
