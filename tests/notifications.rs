use app::jobs::SendEmail;
use app::models::{MailSettings, Notification, SecuritySettings, SettingsGroup, User};
use app::testing::user_with_role;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

async fn enable_mail() -> laravel::Result<()> {
    let mut settings = MailSettings {
        enabled: true,
        host: "smtp.example.com".into(),
        from_address: "noreply@example.com".into(),
        username: "noreply@example.com".into(),
        ..Default::default()
    };
    settings.set_password("smtp-pass")?;
    settings.save().await
}

#[laravel::test]
async fn a_locked_account_notifies_its_owner_in_app_and_by_email(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    enable_mail().await?;
    SecuritySettings {
        max_failed_logins: 3,
        lockout_minutes: 15,
        log_retention_days: 90,
    }
    .save()
    .await?;
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..3 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    let notifications = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .get()
        .await?;
    assert_eq!(notifications.len(), 1);
    assert_eq!(notifications[0].kind, "account.locked");

    let email = user.email.clone();
    queue.assert_pushed_where::<SendEmail>(move |job| job.to == email);

    Ok(())
}

#[laravel::test]
async fn no_email_is_queued_while_smtp_is_off(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/profile/security")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "Brand-New-Pass-42!"),
            ("password_confirmation", "Brand-New-Pass-42!"),
        ])
        .await
        .assert_valid(&[]);

    assert_eq!(Notification::unread_count(user.id).await?, 1);
    queue.assert_not_pushed::<SendEmail>();

    Ok(())
}

#[laravel::test]
async fn users_can_opt_out_of_email_per_kind(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    enable_mail().await?;
    let admin = user_with_role("Admin").await?;
    let user = User::factory().create().await?;

    app.put("/profile/notifications")
        .acting_as(&user)
        .form([("email[]", "account.locked")])
        .await
        .assert_redirect();
    let user = User::find(user.id).await?.unwrap();
    assert!(!user.wants_email("account.roles_changed"));

    let manager = app::models::Role::first_where(app::models::Role::name.eq("Manager"))
        .await?
        .unwrap();
    app.post(format!("/roles/{}/members", manager.uuid))
        .acting_as(&admin)
        .form([("user_ids[]", user.id.to_string().as_str())])
        .await
        .assert_redirect();

    assert_eq!(Notification::unread_count(user.id).await?, 1);
    queue.assert_not_pushed::<SendEmail>();

    Ok(())
}

#[laravel::test]
async fn notifications_can_be_read_and_are_private(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Viewer").await?;
    let other = user_with_role("Viewer").await?;
    app::models::notify(
        std::slice::from_ref(&other),
        app::models::Notice::new("account.roles_changed", "info", "Private", "for the other user"),
    )
    .await?;
    let notification = Notification::first_where(Notification::user_id.eq(other.id))
        .await?
        .unwrap();

    app.get("/notifications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("for the other user");
    app.delete(format!("/notifications/{}", notification.uuid))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.post("/notifications/read")
        .acting_as(&user)
        .form([("id", notification.id.to_string().as_str())])
        .await
        .assert_not_found();

    app.post("/notifications/read")
        .acting_as(&other)
        .form([("id", notification.id.to_string().as_str())])
        .await
        .assert_redirect();
    assert_eq!(Notification::unread_count(other.id).await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_smtp_password_is_encrypted_and_never_shown(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/mail")
        .acting_as(&admin)
        .form([
            ("enabled", "1"),
            ("host", "smtp.office365.com"),
            ("port", "587"),
            ("encryption", "starttls"),
            ("username", "noreply@cabin.co.id"),
            ("password", "Smtp-Secret-77"),
            ("from_address", "noreply@cabin.co.id"),
            ("from_name", "Cabin"),
            ("timeout_seconds", "10"),
        ])
        .await
        .assert_redirect();

    let settings = MailSettings::load().await?;
    assert!(!settings.password.as_deref().unwrap().contains("Smtp-Secret"));
    assert_eq!(settings.password()?.as_deref(), Some("Smtp-Secret-77"));

    app.get("/system/mail")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see("Smtp-Secret-77");

    Ok(())
}

#[laravel::test]
async fn the_test_email_reports_connection_errors(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;
    let mut settings = MailSettings {
        enabled: true,
        host: "127.0.0.1".into(),
        port: 1,
        encryption: "none".into(),
        from_address: "noreply@example.com".into(),
        timeout_seconds: 2,
        ..Default::default()
    };
    settings.set_password("x")?;
    settings.save().await?;

    app.post("/system/mail/test").acting_as(&admin).await.assert_redirect();

    assert!(
        app::models::LogEntry::query()
            .filter(app::models::LogEntry::event.eq("settings.mail_tested"))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn new_notifications_are_pushed_to_the_users_private_channel(_app: Application) -> laravel::Result<()> {
    let broadcasts = laravel::broadcast::fake();
    let user = user_with_role("Viewer").await?;

    app::models::notify(
        std::slice::from_ref(&user),
        app::models::Notice::new(
            "account.roles_changed",
            "info",
            "Roles changed",
            "You are now an editor",
        ),
    )
    .await?;

    let records = broadcasts.broadcast_named("notification.created");
    assert_eq!(records[0].channels, [format!("private-users.{}", user.id)]);
    assert_eq!(records[0].payload["title"], "Roles changed");

    Ok(())
}
