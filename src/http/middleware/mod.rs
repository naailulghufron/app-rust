mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Lets the request through only when the user holds the permission, like Spatie's `permission:` middleware.
#[middleware]
pub async fn permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    name: &'static str,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    laravel::abort_unless(user.has_permission_to(name).await?, 403)?;

    Ok(next.run(request).await)
}

/// Lets the request through only when the user has the role, like Spatie's `role:` middleware.
#[middleware]
pub async fn role(auth: Auth<User>, request: Request, next: Next, name: &'static str) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    laravel::abort_unless(user.has_role(name).await?, 403)?;

    Ok(next.run(request).await)
}
