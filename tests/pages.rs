use app::models::User;
use app::testing::user_with_role;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_view_the_user_list(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Admin").await?;
    create!(User::factory() { name: "Ada Lovelace" }).await?;

    app.get("/users")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Ada Lovelace");

    Ok(())
}

#[laravel::test]
async fn the_user_list_can_be_searched(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Admin").await?;
    create!(User::factory() { name: "Ada Lovelace" }).await?;
    create!(User::factory() { name: "Grace Hopper" }).await?;

    app.get("/users?search=grace")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Grace Hopper")
        .assert_dont_see("Ada Lovelace");

    Ok(())
}

#[laravel::test]
async fn users_can_view_analytics(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Admin").await?;

    app.get("/analytics").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_view_app_pages(app: Application) {
    for path in ["/users", "/analytics", "/settings/profile", "/settings/password"] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Admin").await?;

    app.put("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", "NEW@example.com")])
        .await
        .assert_redirect();

    let user = User::find(user.id).await?.unwrap();
    assert_eq!(user.name, "New Name");
    assert_eq!(user.email, "new@example.com");

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .from("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-Secret-123!"),
            ("password_confirmation", "new-Secret-123!"),
        ])
        .await
        .assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_correct(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .from("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong"),
            ("password", "new-Secret-123!"),
            ("password_confirmation", "new-Secret-123!"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}
