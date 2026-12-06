use app::models::{LogEntry, User};
use app::testing::user_with_role;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn every_user_can_open_their_account_pages(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;

    app.get("/profile").acting_as(&viewer).await.assert_ok();
    app.get("/profile/security").acting_as(&viewer).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_security_page_lists_recent_sign_ins(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Viewer").await?;
    LogEntry::activity(Some(&user), "auth.login", "Logged in (local)").await?;

    app.get("/profile/security")
        .acting_as(&user)
        .await
        .assert_see("auth.login");

    Ok(())
}

#[laravel::test]
async fn directory_users_cannot_change_their_password_here(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", auth_source: "ldap" }).await?;

    app.put("/profile/security")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "Brand-New-Pass-42!"),
            ("password_confirmation", "Brand-New-Pass-42!"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn sso_users_cannot_change_their_email(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { auth_source: "microsoft" }).await?;

    app.put("/profile")
        .from("/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", "other@example.com")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect();

    assert_eq!(User::find(user.id).await?.unwrap().name, "New Name");

    Ok(())
}
