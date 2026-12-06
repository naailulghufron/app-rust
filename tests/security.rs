use app::models::{ChainStatus, LogEntry, SecuritySettings, User};
use app::testing::user_with_role;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;

async fn fresh(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.unwrap())
}

#[laravel::test]
async fn repeated_failed_logins_lock_the_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..SecuritySettings::default().max_failed_logins {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    assert!(fresh(&user).await?.is_locked());

    // Even the right password is refused while locked.
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    assert!(
        LogEntry::query()
            .filter(LogEntry::event.eq("auth.locked"))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn a_successful_login_records_when_and_from_where(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    let user = fresh(&user).await?;
    assert!(user.last_login_at.is_some());
    assert!(user.last_login_ip.is_some());

    Ok(())
}

#[laravel::test]
async fn disabled_accounts_cannot_sign_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: false }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn disabling_an_account_ends_its_session(app: Application) -> laravel::Result<()> {
    let mut user = user_with_role("Admin").await?;
    update!(user { is_active: false }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_must_change_a_password_set_by_an_admin(app: Application) -> laravel::Result<()> {
    let mut user = user_with_role("Admin").await?;
    update!(user {
        must_change_password: true
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/profile/security");
    app.get("/profile/security").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_clears_the_requirement(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", must_change_password: true }).await?;

    app.put("/profile/security")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "Brand-New-Pass-42!"),
            ("password_confirmation", "Brand-New-Pass-42!"),
        ])
        .await
        .assert_valid(&[]);

    let user = fresh(&user).await?;
    assert!(!user.must_change_password);
    assert!(user.password_changed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn weak_passwords_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/profile/security")
        .from("/profile/security")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "alllowercase1"),
            ("password_confirmation", "alllowercase1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_unlock_an_account(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let mut user = User::factory().create().await?;
    update!(user {
        locked_until: Some(laravel::now().plus(10.minutes()).timestamp())
    })
    .await?;

    app.put(format!("/users/{}", user.uuid))
        .acting_as(&admin)
        .form([
            ("name", user.name.as_str()),
            ("email", user.email.as_str()),
            ("active", "1"),
            ("unlock", "1"),
        ])
        .await
        .assert_redirect_to("/users");

    assert!(!fresh(&user).await?.is_locked());

    Ok(())
}

#[laravel::test]
async fn denied_access_is_logged(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;

    app.get("/users").acting_as(&viewer).await.assert_forbidden();

    let logged = LogEntry::query()
        .filter(LogEntry::event.eq("access.denied") & LogEntry::user_id.eq(viewer.id))
        .exists()
        .await?;
    assert!(logged);

    Ok(())
}

#[laravel::test]
async fn the_audit_log_detects_tampering(app: Application) -> laravel::Result<()> {
    let _ = app;
    let admin = user_with_role("Admin").await?;
    LogEntry::activity(Some(&admin), "a", "first").await?;
    LogEntry::activity_with(Some(&admin), "b", "second", json!({ "z": 1, "a": [1, 2] })).await?;
    LogEntry::activity(Some(&admin), "c", "third").await?;

    assert!(matches!(
        LogEntry::verify_chain().await?,
        ChainStatus::Intact { checked: 3 }
    ));

    let mut second = LogEntry::first_where(LogEntry::event.eq("b")).await?.unwrap();
    let tampered_id = second.id;
    update!(second { message: "edited" }).await?;

    match LogEntry::verify_chain().await? {
        ChainStatus::Broken { entry_id, .. } => assert_eq!(entry_id, tampered_id),
        ChainStatus::Intact { .. } => panic!("tampering went unnoticed"),
    }

    Ok(())
}

#[laravel::test]
async fn backups_are_encrypted_at_rest(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;

    app.post("/backups")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/backups");

    let files: Vec<String> = laravel::stream::TryStreamExt::try_collect(storage::files("backups")?).await?;
    let bytes = storage::get(&files[0]).await?;
    assert!(!bytes.starts_with(&[0x1f, 0x8b]), "backup is plain gzip");
    assert!(!String::from_utf8_lossy(&bytes).contains(&admin.email));

    Ok(())
}

#[laravel::test]
async fn responses_carry_security_headers(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("cache-control", "no-store, private");

    Ok(())
}
