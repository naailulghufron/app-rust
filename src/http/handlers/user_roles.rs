use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::users;
use crate::models::{LogEntry, Role, User};
use serde_json::json;

#[laravel::input]
#[validate(authenticated)]
pub struct UserRoles {
    #[serde(default)]
    #[validate(each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

pub async fn edit(user: User) -> laravel::Result<Page> {
    let roles = Role::query()
        .with_count(Role::permissions)
        .order_by(Role::name)
        .get()
        .await?;
    let assigned: Vec<u64> = user.roles().get().await?.iter().map(|role| role.id).collect();

    Ok(inertia::render("Users/Roles", props! { user, roles, assigned }))
}

pub async fn update(
    Authenticated(current): Authenticated<User>,
    user: User,
    Valid(form): Valid<UserRoles>,
) -> laravel::Result<Redirect> {
    // Changing your own roles could lock you out of this screen.
    laravel::abort_if(current.id == user.id, 403)?;

    let changes = user.roles().sync(&form.role_ids).await?;

    LogEntry::activity_with(
        Some(&current),
        "user.roles_updated",
        format!("Changed roles of {}", user.name),
        json!({ "user_id": user.id, "attached": changes.attached, "detached": changes.detached }),
    )
    .await?;

    inertia::flash("toast", format!("Roles updated for {}.", user.name))?;

    Ok(redirect!(users::index))
}
