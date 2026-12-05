use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[default]
    #[validate(max_length(100))]
    search: String,
}

pub async fn index(_: Authenticated<User>, Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let mut users = User::query().with(User::roles).order_by(User::created_at.desc());

    if !filters.search.is_empty() {
        let term = format!("%{}%", filters.search);
        users = users.filter(User::name.like(&term) | User::email.like(&term));
    }

    let users = users.paginate(10).await?.with_query_string();

    Ok(inertia::render("Users/Index", props! { users, filters }))
}
