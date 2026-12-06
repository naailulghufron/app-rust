use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::roles;
use crate::models::{LogEntry, Permission, Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct RoleForm {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
    #[serde(default)]
    #[validate(each(exists(Permission::id)))]
    permission_ids: Vec<u64>,
}

pub async fn index() -> laravel::Result<Page> {
    let roles = Role::query()
        .with_count((Role::permissions, Role::users))
        .order_by(Role::name)
        .get()
        .await?;

    let mut rows = Vec::with_capacity(roles.len());
    for role in &roles {
        let members: Vec<String> = role
            .users()
            .query()
            .order_by(User::name)
            .limit(4)
            .get()
            .await?
            .into_iter()
            .map(|user| user.name)
            .collect();
        rows.push(json!({ "role": role, "members": members }));
    }

    Ok(inertia::render(
        "Roles/Index",
        props! { roles => rows, totalPermissions => Permission::query().count().await? },
    ))
}

/// The role's summary, its permission matrix and its members.
pub async fn show(role: Role) -> laravel::Result<Page> {
    let granted: Vec<u64> = role
        .permissions()
        .get()
        .await?
        .iter()
        .map(|permission| permission.id)
        .collect();
    let members = role.users().query().order_by(User::name).get().await?;

    Ok(inertia::render(
        "Roles/Show",
        props! { role, permissions => all_permissions().await?, granted, members },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Roles/Form",
        props! { role => None::<Role>, permissions => all_permissions().await?, granted => Vec::<u64>::new() },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    ensure_unique_name(&form.name, None).await?;

    let role = create!(Role {
        name: &form.name,
        description: form.description.as_deref()
    })
    .await?;
    role.permissions().sync(&form.permission_ids).await?;

    LogEntry::activity_with(
        Some(&user),
        "role.created",
        format!("Created role {}", role.name),
        json!({ "role_id": role.id, "permission_ids": form.permission_ids }),
    )
    .await?;

    inertia::flash("toast", "Role created.")?;

    Ok(Redirect::to(format!("/roles/{}", role.uuid)))
}

pub async fn edit(role: Role) -> laravel::Result<Page> {
    let granted: Vec<u64> = role
        .permissions()
        .get()
        .await?
        .iter()
        .map(|permission| permission.id)
        .collect();

    Ok(inertia::render(
        "Roles/Form",
        props! { role, permissions => all_permissions().await?, granted },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut role: Role,
    Valid(form): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(role.is_super_admin(), 403)?;
    ensure_unique_name(&form.name, Some(role.id)).await?;

    update!(role {
        name: &form.name,
        description: form.description.as_deref()
    })
    .await?;
    let changes = role.permissions().sync(&form.permission_ids).await?;

    LogEntry::activity_with(
        Some(&user),
        "role.updated",
        format!("Updated role {}", role.name),
        json!({ "role_id": role.id, "attached": changes.attached, "detached": changes.detached }),
    )
    .await?;

    inertia::flash("toast", "Role updated.")?;

    Ok(Redirect::to(format!("/roles/{}", role.uuid)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    laravel::abort_if(role.is_super_admin(), 403)?;

    let name = role.name.clone();
    role.delete().await?;

    LogEntry::activity_warning(Some(&user), "role.deleted", format!("Deleted role {name}")).await?;

    inertia::flash("toast", "Role deleted.")?;

    Ok(redirect!(roles::index))
}

async fn all_permissions() -> laravel::Result<Vec<Permission>> {
    Permission::query().order_by(Permission::name).get().await
}

async fn ensure_unique_name(name: &str, except: Option<u64>) -> laravel::Result<()> {
    let mut taken = Role::query().filter(Role::name.eq(name));

    if let Some(id) = except {
        taken = taken.filter(Role::id.ne(id));
    }

    if taken.exists().await? {
        invalid!(name => "This role name is already taken.");
    }

    Ok(())
}
