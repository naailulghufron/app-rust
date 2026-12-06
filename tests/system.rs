use app::models::{
    GeneralSettings, LdapSettings, LogEntry, MicrosoftSettings, Role, SecuritySettings, SettingsGroup, User,
};
use app::testing::user_with_role;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_microsoft() -> Application {
    app::testing::configure()
        .with_env("MICROSOFT_CLIENT_ID", "client")
        .with_env("MICROSOFT_CLIENT_SECRET", "secret")
        .with_env("MICROSOFT_TENANT", "00000000-0000-0000-0000-000000000001")
        .create()
}

#[laravel::test]
async fn system_settings_require_permission(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Manager").await?;
    let admin = user_with_role("Super Admin").await?;

    for page in [
        "/system/general",
        "/system/security",
        "/system/microsoft",
        "/system/ldap",
    ] {
        app.get(page).acting_as(&manager).await.assert_forbidden();
        app.get(page).acting_as(&admin).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn general_settings_are_saved_and_shared_with_every_page(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/general")
        .from("/system/general")
        .acting_as(&admin)
        .form([
            ("app_name", "Cabin ERP"),
            ("company_name", "PT Cabin"),
            ("timezone", "Asia/Makassar"),
            ("date_format", "d/m/Y"),
            ("time_24h", "1"),
            ("week_start", "1"),
            ("number_locale", "en-US"),
            ("currency", "USD"),
        ])
        .await
        .assert_redirect_to("/system/general");

    let settings = GeneralSettings::load().await?;
    assert_eq!(
        (settings.timezone.as_str(), settings.currency.as_str()),
        ("Asia/Makassar", "USD")
    );

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_see("Cabin ERP")
        .assert_see("Makassar");

    Ok(())
}

#[laravel::test]
async fn invalid_time_zones_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/general")
        .from("/system/general")
        .acting_as(&admin)
        .form([
            ("app_name", "X"),
            ("timezone", "Mars/Olympus"),
            ("date_format", "d M Y"),
            ("week_start", "1"),
            ("number_locale", "id-ID"),
            ("currency", "IDR"),
        ])
        .await
        .assert_redirect_back_with_errors(&["timezone"]);

    Ok(())
}

#[laravel::test]
async fn the_lockout_limit_comes_from_security_settings(app: Application) -> laravel::Result<()> {
    SecuritySettings {
        max_failed_logins: 3,
        lockout_minutes: 5,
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

    assert!(User::find(user.id).await?.unwrap().is_locked());

    Ok(())
}

#[laravel::test]
async fn the_ldap_bind_password_is_encrypted_and_never_shown(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/ldap")
        .acting_as(&admin)
        .form([
            ("enabled", "1"),
            ("host", "dc01.corp.local"),
            ("port", "389"),
            ("encryption", "starttls"),
            ("base_dn", "DC=corp,DC=local"),
            ("bind_dn", "CN=svc,DC=corp,DC=local"),
            ("bind_password", "Sup3r-Secret!"),
            ("user_filter", "(sAMAccountName={username})"),
            ("email_attribute", "mail"),
            ("name_attribute", "displayName"),
            ("timeout_seconds", "5"),
        ])
        .await
        .assert_redirect();

    let settings = LdapSettings::load().await?;
    assert_ne!(settings.bind_password.as_deref(), Some("Sup3r-Secret!"));
    assert_eq!(settings.bind_password()?.as_deref(), Some("Sup3r-Secret!"));

    app.get("/system/ldap")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see("Sup3r-Secret!");

    Ok(())
}

#[laravel::test]
async fn an_unreachable_directory_is_reported_without_locking_anyone(app: Application) -> laravel::Result<()> {
    let mut settings = LdapSettings {
        enabled: true,
        host: "127.0.0.1".into(),
        port: 1,
        encryption: "none".into(),
        ..Default::default()
    };
    settings.base_dn = "DC=corp,DC=local".into();
    settings.bind_dn = "CN=svc".into();
    settings.timeout_seconds = 1;
    settings.set_bind_password("x")?;
    settings.save().await?;

    app.post("/login")
        .from("/login")
        .form([("email", "jdoe"), ("password", "whatever")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    assert!(
        LogEntry::query()
            .filter(LogEntry::event.eq("auth.directory_error"))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn empty_directory_passwords_are_refused() -> laravel::Result<()> {
    let settings = LdapSettings {
        enabled: true,
        ..Default::default()
    };

    assert!(app::directory::authenticate(&settings, "jdoe", "").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn microsoft_sign_in_is_hidden_until_enabled(app: Application) {
    app.get("/auth/microsoft/redirect").await.assert_not_found();
}

#[laravel::test(app = app_with_microsoft)]
async fn microsoft_users_can_sign_in_and_be_provisioned(app: Application) -> laravel::Result<()> {
    let viewer = Role::first_where(Role::name.eq("Viewer")).await?.unwrap();
    MicrosoftSettings {
        enabled: true,
        allowed_domains: vec!["cabin.co.id".into()],
        auto_create: true,
        default_role_id: Some(viewer.id),
    }
    .save()
    .await?;

    let _social = social::fake().with(
        Provider::MICROSOFT,
        social::User::fake("entra-1")
            .name("Siti Aminah")
            .verified_email("siti@cabin.co.id"),
    );

    app.get("/auth/microsoft/redirect").await.assert_redirect();
    app.get("/auth/microsoft/callback")
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("siti@cabin.co.id")).await?.unwrap();
    assert_eq!(user.auth_source, "microsoft");
    assert!(user.has_role("Viewer").await?);

    Ok(())
}

#[laravel::test(app = app_with_microsoft)]
async fn microsoft_sign_in_rejects_other_domains(app: Application) -> laravel::Result<()> {
    MicrosoftSettings {
        enabled: true,
        allowed_domains: vec!["cabin.co.id".into()],
        auto_create: true,
        default_role_id: None,
    }
    .save()
    .await?;

    let _social = social::fake().with(
        Provider::MICROSOFT,
        social::User::fake("x").verified_email("eve@evil.com"),
    );

    app.get("/auth/microsoft/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    assert!(User::first_where(User::email.eq("eve@evil.com")).await?.is_none());

    Ok(())
}

#[laravel::test(app = app_with_microsoft)]
async fn microsoft_accounts_cannot_use_a_local_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", auth_source: "microsoft" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}
