use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let users = User::query().count().await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            users => users,
            memberSince => user.created_at,
        },
    ))
}
