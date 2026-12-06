use app::models::{Permission, Role};
use app::testing::user_with_role;
use laravel::testing::prelude::*;

#[laravel::test]
async fn permissions_come_from_roles(app: Application) -> laravel::Result<()> {
    let _ = app;
    let viewer = user_with_role("Viewer").await?;

    assert!(viewer.has_role("Viewer").await?);
    assert!(viewer.has_permission_to("dashboard.view").await?);
    assert!(!viewer.has_permission_to("users.view").await?);

    Ok(())
}

#[laravel::test]
async fn super_admins_have_every_permission(app: Application) -> laravel::Result<()> {
    let _ = app;
    let admin = user_with_role("Super Admin").await?;

    assert!(admin.has_permission_to("roles.delete").await?);
    assert_eq!(
        admin.permission_names().await?.len(),
        Permission::query().count().await? as usize
    );

    Ok(())
}

#[laravel::test]
async fn permissions_can_be_granted_directly(app: Application) -> laravel::Result<()> {
    let _ = app;
    let user = user_with_role("Viewer").await?;
    let permission = Permission::query()
        .filter(Permission::name.eq("users.view"))
        .first_or_fail()
        .await?;

    user.permissions().attach(&permission).await?;

    assert!(user.has_permission_to("users.view").await?);

    Ok(())
}

#[laravel::test]
async fn routes_require_the_permission(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;

    app.get("/dashboard").acting_as(&viewer).await.assert_ok();
    app.get("/users").acting_as(&viewer).await.assert_forbidden();
    app.get("/roles").acting_as(&viewer).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_create_a_role_with_permissions(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.post("/roles")
        .acting_as(&admin)
        .form([
            ("name", "Auditor"),
            ("permission_ids[]", "1"),
            ("permission_ids[]", "2"),
        ])
        .await
        .assert_redirect();

    let role = Role::query().filter(Role::name.eq("Auditor")).first_or_fail().await?;
    assert_eq!(role.permissions().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn role_names_must_be_unique(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.post("/roles")
        .from("/roles/create")
        .acting_as(&admin)
        .form([("name", "Manager")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_role_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;
    let role = Role::query()
        .filter(Role::name.eq("Super Admin"))
        .first_or_fail()
        .await?;

    app.delete(format!("/roles/{}", role.uuid))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_role_page_shows_permissions_and_members(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let manager = Role::query().filter(Role::name.eq("Manager")).first_or_fail().await?;
    let member = user_with_role("Manager").await?;

    app.get(format!("/roles/{}", manager.uuid))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see(&member.email)
        .assert_see("analytics.view");

    Ok(())
}

#[laravel::test]
async fn admins_can_add_and_remove_role_members(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let manager = Role::query().filter(Role::name.eq("Manager")).first_or_fail().await?;
    let user = app::models::User::factory().create().await?;

    app.post(format!("/roles/{}/members", manager.uuid))
        .acting_as(&admin)
        .form([("user_ids[]", user.id.to_string().as_str())])
        .await
        .assert_redirect();
    assert!(user.has_role("Manager").await?);

    app.delete(format!("/roles/{}/members/{}", manager.uuid, user.uuid))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(!user.has_role("Manager").await?);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_change_super_admin_members_or_their_own(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let super_admin = Role::query()
        .filter(Role::name.eq("Super Admin"))
        .first_or_fail()
        .await?;
    let admin_role = Role::query().filter(Role::name.eq("Admin")).first_or_fail().await?;
    let user = app::models::User::factory().create().await?;

    app.post(format!("/roles/{}/members", super_admin.uuid))
        .acting_as(&admin)
        .form([("user_ids[]", user.id.to_string().as_str())])
        .await
        .assert_forbidden();

    app.delete(format!("/roles/{}/members/{}", admin_role.uuid, admin.uuid))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}
