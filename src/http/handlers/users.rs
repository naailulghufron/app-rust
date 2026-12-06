use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::users as routes;
use crate::models::{LogEntry, Notice, Role, SUPER_ADMIN, User, notify};

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[default]
    #[validate(max_length(100))]
    search: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[serde(default)]
    verified: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    must_change_password: bool,
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    /// Left blank to keep the current password.
    #[validate(password, confirmed)]
    password: Option<Password>,
    #[serde(default)]
    verified: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    must_change_password: bool,
    #[serde(default)]
    unlock: bool,
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let mut users = User::query().with(User::roles).order_by(User::created_at.desc());

    if !filters.search.is_empty() {
        let term = format!("%{}%", filters.search);
        users = users.filter(User::name.like(&term) | User::email.like(&term));
    }

    let users = users.paginate(10).await?.with_query_string();

    Ok(inertia::render("Users/Index", props! { users, filters }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Users/Form",
        props! { user => None::<User>, roles => role_options().await?, assigned => Vec::<u64>::new() },
    ))
}

pub async fn store(
    Authenticated(current): Authenticated<User>,
    Valid(form): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    guard_super_admin_roles(&current, &form.role_ids).await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        email_verified_at: verified_at(form.verified, None),
        is_active: form.active,
        must_change_password: form.must_change_password,
        password_changed_at: Some(laravel::now().timestamp()),
    })
    .await?;
    user.roles().sync(&form.role_ids).await?;

    LogEntry::activity_with(
        Some(&current),
        "user.created",
        format!("Created user {}", user.email),
        json!({ "user_id": user.id, "role_ids": form.role_ids }),
    )
    .await?;
    inertia::flash("toast", format!("User {} created.", user.name))?;

    Ok(redirect!(routes::index))
}

pub async fn edit(Authenticated(current): Authenticated<User>, user: User) -> laravel::Result<Page> {
    guard_super_admin_target(&current, &user).await?;

    let assigned: Vec<u64> = user.roles().get().await?.iter().map(|role| role.id).collect();

    Ok(inertia::render(
        "Users/Form",
        props! { user, roles => role_options().await?, assigned },
    ))
}

pub async fn update(
    Authenticated(current): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    guard_super_admin_target(&current, &user).await?;

    // Disabling yourself would end your own session mid-request.
    let active = form.active || current.id == user.id;
    let verified = verified_at(form.verified, user.email_verified_at);
    update!(user {
        name: &form.name,
        email: &form.email,
        email_verified_at: verified,
        is_active: active,
        must_change_password: form.must_change_password,
    })
    .await?;

    if let Some(password) = &form.password {
        update!(user {
            password: password,
            password_changed_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    if form.unlock && user.locked_until.is_some() {
        update!(user {
            locked_until: None::<Timestamp>,
            failed_login_attempts: 0
        })
        .await?;
        LogEntry::activity(Some(&current), "user.unlocked", format!("Unlocked user {}", user.email)).await?;
    }

    // Changing your own roles could lock you out of user management.
    let changes = if current.id == user.id {
        None
    } else {
        guard_super_admin_roles(&current, &form.role_ids).await?;
        let changes = user.roles().sync(&form.role_ids).await?;
        if !changes.attached.is_empty() || !changes.detached.is_empty() {
            let roles = user.role_names().await?.join(", ");
            let roles = if roles.is_empty() {
                "no roles".to_string()
            } else {
                roles
            };
            notify(
                std::slice::from_ref(&user),
                Notice::new(
                    "account.roles_changed",
                    "info",
                    "Your access changed",
                    format!("{} changed your roles. You now have: {roles}.", current.name),
                ),
            )
            .await?;
        }
        Some(changes)
    };

    LogEntry::activity_with(
        Some(&current),
        "user.updated",
        format!("Updated user {}", user.email),
        json!({
            "user_id": user.id,
            "password_changed": form.password.is_some(),
            "active": active,
            "must_change_password": form.must_change_password,
            "roles_attached": changes.as_ref().map(|changes| &changes.attached),
            "roles_detached": changes.as_ref().map(|changes| &changes.detached),
        }),
    )
    .await?;
    inertia::flash("toast", format!("User {} updated.", user.name))?;

    Ok(redirect!(routes::index))
}

pub async fn destroy(Authenticated(current): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    laravel::abort_if(current.id == user.id, 403)?;
    guard_super_admin_target(&current, &user).await?;

    let email = user.email.clone();
    user.delete().await?;

    LogEntry::activity_warning(Some(&current), "user.deleted", format!("Deleted user {email}")).await?;
    inertia::flash("toast", format!("User {email} deleted."))?;

    Ok(redirect!(routes::index))
}

async fn role_options() -> laravel::Result<Vec<Role>> {
    Role::query().order_by(Role::name).get().await
}

/// Keeps the first verification time when the box stays ticked.
fn verified_at(verified: bool, current: Option<Timestamp>) -> Option<Timestamp> {
    verified.then(|| current.unwrap_or_else(|| laravel::now().timestamp()))
}

/// Only a Super Admin may manage another Super Admin.
async fn guard_super_admin_target(current: &User, target: &User) -> laravel::Result<()> {
    if current.id != target.id && target.is_super_admin().await? {
        laravel::abort_unless(current.is_super_admin().await?, 403)?;
    }

    Ok(())
}

/// Only a Super Admin may hand out the Super Admin role.
async fn guard_super_admin_roles(current: &User, role_ids: &[u64]) -> laravel::Result<()> {
    let grants_super_admin = Role::query()
        .filter(Role::name.eq(SUPER_ADMIN) & Role::id.is_in(role_ids.iter().copied()))
        .exists()
        .await?;

    if grants_super_admin {
        laravel::abort_unless(current.is_super_admin().await?, 403)?;
    }

    Ok(())
}
