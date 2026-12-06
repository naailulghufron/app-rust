use app::models::{Role, User};
use app::testing::user_with_role;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn role_id(name: &str) -> laravel::Result<String> {
    Ok(Role::query()
        .filter(Role::name.eq(name))
        .first_or_fail()
        .await?
        .id
        .to_string())
}

#[laravel::test]
async fn admins_can_create_a_user_with_roles(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let manager = role_id("Manager").await?;

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "New Person"),
            ("email", "NEW@example.com"),
            ("password", "Secret-Pass-123!"),
            ("password_confirmation", "Secret-Pass-123!"),
            ("verified", "1"),
            ("active", "1"),
            ("role_ids[]", manager.as_str()),
        ])
        .await
        .assert_redirect_to("/users");

    let user = User::first_where(User::email.eq("new@example.com")).await?.unwrap();
    assert!(user.email_verified_at.is_some());
    assert!(user.has_role("Manager").await?);

    app.post("/login")
        .form([("email", "new@example.com"), ("password", "Secret-Pass-123!")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn creating_a_user_validates_input(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.post("/users")
        .from("/users/create")
        .acting_as(&admin)
        .form([
            ("name", ""),
            ("email", admin.email.as_str()),
            ("password", "a"),
            ("password_confirmation", "b"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_update_a_user_and_keep_the_password(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let user = create!(User::factory() { password: "password" }).await?;
    let viewer = role_id("Viewer").await?;

    app.put(format!("/users/{}", user.uuid))
        .acting_as(&admin)
        .form([
            ("name", "Renamed"),
            ("email", user.email.as_str()),
            ("password", ""),
            ("password_confirmation", ""),
            ("active", "1"),
            ("role_ids[]", viewer.as_str()),
        ])
        .await
        .assert_redirect_to("/users");

    let updated = User::find(user.id).await?.unwrap();
    assert_eq!(updated.name, "Renamed");
    assert!(updated.email_verified_at.is_none());
    assert!(updated.has_role("Viewer").await?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn users_cannot_change_their_own_roles(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let viewer = role_id("Viewer").await?;

    app.put(format!("/users/{}", admin.uuid))
        .acting_as(&admin)
        .form([
            ("name", "Me"),
            ("email", admin.email.as_str()),
            ("verified", "1"),
            ("role_ids[]", viewer.as_str()),
        ])
        .await
        .assert_redirect_to("/users");

    assert!(admin.has_role("Admin").await?);
    assert!(!admin.has_role("Viewer").await?);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_grant_or_manage_super_admins(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let owner = user_with_role("Super Admin").await?;
    let user = User::factory().create().await?;
    let super_admin = role_id("Super Admin").await?;

    app.put(format!("/users/{}", user.uuid))
        .acting_as(&admin)
        .form([
            ("name", "X"),
            ("email", user.email.as_str()),
            ("role_ids[]", super_admin.as_str()),
        ])
        .await
        .assert_forbidden();

    app.get(format!("/users/{}/edit", owner.uuid))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", owner.uuid))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_user_but_not_themselves(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let user = User::factory().create().await?;

    app.delete(format!("/users/{}", user.uuid))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");
    assert!(User::find(user.id).await?.is_none());

    app.delete(format!("/users/{}", admin.uuid))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn managers_cannot_change_users(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Manager").await?;
    let user = User::factory().create().await?;

    app.get("/users/create").acting_as(&manager).await.assert_forbidden();
    app.get(format!("/users/{}/edit", user.uuid))
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", user.uuid))
        .acting_as(&manager)
        .await
        .assert_forbidden();

    Ok(())
}
