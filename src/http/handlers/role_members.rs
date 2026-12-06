use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{LogEntry, Notice, Role, User, notify};

#[laravel::input]
#[validate(authenticated)]
pub struct AddMembers {
    #[validate(bail, required, min_items(1), max_items(100), each(exists(User::id)))]
    user_ids: Vec<u64>,
}

/// Adds users to a role from the role's page.
pub async fn store(
    Authenticated(current): Authenticated<User>,
    role: Role,
    Valid(form): Valid<AddMembers>,
) -> laravel::Result<Redirect> {
    guard(&current, &role).await?;

    // Changing your own roles could lock you out, as on the user form.
    let user_ids: Vec<u64> = form.user_ids.into_iter().filter(|id| *id != current.id).collect();
    let mut added = Vec::new();
    for id in &user_ids {
        let user = User::find_or_fail(*id).await?;
        if !user.has_role(&role.name).await? {
            role.users().attach(&user).await?;
            added.push(user.id);
            notify(
                std::slice::from_ref(&user),
                Notice::new(
                    "account.roles_changed",
                    "info",
                    "Your access changed",
                    format!("{} gave you the {} role.", current.name, role.name),
                ),
            )
            .await?;
        }
    }

    LogEntry::activity_with(
        Some(&current),
        "role.members_added",
        format!("Added {} member(s) to role {}", added.len(), role.name),
        json!({ "role_id": role.id, "user_ids": added }),
    )
    .await?;
    inertia::flash("toast", format!("{} member(s) added to {}.", added.len(), role.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(current): Authenticated<User>, role: Role, user: User) -> laravel::Result<Redirect> {
    guard(&current, &role).await?;
    laravel::abort_if(current.id == user.id, 403)?;

    role.users().detach(&user).await?;
    notify(
        std::slice::from_ref(&user),
        Notice::new(
            "account.roles_changed",
            "warning",
            "Your access changed",
            format!("{} removed your {} role.", current.name, role.name),
        ),
    )
    .await?;

    LogEntry::activity_with(
        Some(&current),
        "role.member_removed",
        format!("Removed {} from role {}", user.email, role.name),
        json!({ "role_id": role.id, "user_id": user.id }),
    )
    .await?;
    inertia::flash("toast", format!("{} removed from {}.", user.name, role.name))?;

    Ok(Redirect::back())
}

/// Only a Super Admin may change who holds the Super Admin role.
async fn guard(current: &User, role: &Role) -> laravel::Result<()> {
    if role.is_super_admin() {
        laravel::abort_unless(current.is_super_admin().await?, 403)?;
    }

    Ok(())
}
