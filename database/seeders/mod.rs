use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Permission, Role, SUPER_ADMIN, User};

const PERMISSIONS: &[(&str, &str)] = &[
    ("dashboard.view", "View the dashboard"),
    ("analytics.view", "View analytics reports"),
    ("users.view", "View the user list"),
    ("users.create", "Create users"),
    ("users.edit", "Edit users and their roles"),
    ("users.delete", "Delete users"),
    ("roles.view", "View roles and permissions"),
    ("roles.create", "Create roles"),
    ("roles.edit", "Edit roles and their permissions"),
    ("roles.delete", "Delete roles"),
    ("logs.view", "View activity and application logs"),
    ("logs.manage", "Manage log sources and API keys"),
    ("backups.manage", "Create, download, upload and delete backups"),
    ("backups.restore", "Restore a backup over all application data"),
    ("settings.manage", "Change system settings and sign-in integrations"),
];

const ROLES: &[(&str, &str, &[&str])] = &[
    (SUPER_ADMIN, "Full access to everything", &[]),
    (
        "Admin",
        "Manages users and roles",
        &[
            "dashboard.view",
            "analytics.view",
            "users.view",
            "users.create",
            "users.edit",
            "users.delete",
            "roles.view",
            "roles.create",
            "roles.edit",
            "roles.delete",
            "logs.view",
            "logs.manage",
            "backups.manage",
        ],
    ),
    (
        "Manager",
        "Monitors users and reports",
        &["dashboard.view", "analytics.view", "users.view", "logs.view"],
    ),
    ("Viewer", "Read-only dashboard access", &["dashboard.view"]),
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    permissions().await?;

    let admin = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    admin.assign_role(SUPER_ADMIN).await?;

    let users = User::factory()
        .count(40)
        .sequence(|user, _, index| {
            let joined = laravel::now().minus(((index * 7 % 30) as i64).days());
            user.created_at(joined.timestamp())
                .email_verified_at((index % 4 != 0).then(laravel::now))
        })
        .create()
        .await?;

    for (index, user) in users.iter().enumerate() {
        let role = ["Viewer", "Viewer", "Manager", "Admin"][index % 4];
        user.assign_role(role).await?;
    }

    Ok(())
}

/// Idempotent, so it can run in production to add new permissions and roles.
#[seeder]
pub async fn permissions() -> laravel::Result<()> {
    for (name, description) in PERMISSIONS {
        Permission::first_or_create(
            Permission::name.eq(*name),
            create!(Permission {
                name: *name,
                description: *description
            }),
        )
        .await?;
    }

    for (name, description, granted) in ROLES {
        let role = Role::first_or_create(
            Role::name.eq(*name),
            create!(Role {
                name: *name,
                description: *description
            }),
        )
        .await?;

        let ids: Vec<u64> = Permission::query()
            .filter(Permission::name.is_in(granted.iter().copied()))
            .get()
            .await?
            .iter()
            .map(|permission| permission.id)
            .collect();

        role.permissions().sync(&ids).await?;
    }

    Ok(())
}
