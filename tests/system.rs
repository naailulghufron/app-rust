use app::models::{
    GeneralSettings, LdapSettings, LogEntry, MicrosoftSettings, Role, SecuritySettings, SettingsGroup, User,
};
use app::testing::user_with_role;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn configure_microsoft(auto_create: bool, default_role_id: Option<u64>) -> laravel::Result<()> {
    let mut settings = MicrosoftSettings {
        enabled: true,
        tenant_id: "cabin.co.id".into(),
        client_id: "client-123".into(),
        allowed_domains: vec!["cabin.co.id".into()],
        auto_create,
        default_role_id,
        ..Default::default()
    };
    settings.set_client_secret("very-secret-value-4f2a")?;
    settings.save().await
}

fn fake_microsoft(email: &str) -> client::HttpFake {
    client::fake()
        .with(
            "login.microsoftonline.com/*/token",
            json!({ "access_token": "token", "token_type": "Bearer" }),
        )
        .with(
            "graph.microsoft.com/oidc/userinfo",
            json!({ "sub": "entra-1", "name": "Siti Aminah", "email": email }),
        )
}

/// Starts a sign-in and returns the `state` Microsoft would echo back, plus the redirect response for its cookies.
async fn start_sign_in(app: &Application) -> (String, laravel::testing::TestResponse) {
    let response = app.get("/auth/microsoft/redirect").await;
    let location = response.header("location").expect("redirects to Microsoft").to_string();
    assert!(location.starts_with("https://login.microsoftonline.com/cabin.co.id/oauth2/v2.0/authorize"));
    assert!(location.contains("code_challenge_method=S256"));

    let state = url::Url::parse(&location)
        .unwrap()
        .query_pairs()
        .find(|(key, _)| key == "state")
        .map(|(_, value)| value.into_owned())
        .unwrap();

    (state, response)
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

#[laravel::test]
async fn microsoft_users_can_sign_in_and_be_provisioned(app: Application) -> laravel::Result<()> {
    let viewer = Role::first_where(Role::name.eq("Viewer")).await?.unwrap();
    configure_microsoft(true, Some(viewer.id)).await?;
    let http = fake_microsoft("siti@cabin.co.id");

    let (state, started) = start_sign_in(&app).await;

    app.get(format!("/auth/microsoft/callback?code=abc&state={state}"))
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("siti@cabin.co.id")).await?.unwrap();
    assert_eq!(user.auth_source, "microsoft");
    assert!(user.has_role("Viewer").await?);

    // The token request carried the PKCE verifier and the decrypted secret, and nothing went elsewhere.
    http.assert_sent(|request| {
        let body = String::from_utf8_lossy(request.body());
        request.url().contains("/token") && body.contains("code_verifier=") && body.contains("very-secret-value-4f2a")
    });

    Ok(())
}

#[laravel::test]
async fn a_forged_state_is_refused(app: Application) -> laravel::Result<()> {
    configure_microsoft(true, None).await?;
    let _http = fake_microsoft("siti@cabin.co.id");

    let (_, started) = start_sign_in(&app).await;

    app.get("/auth/microsoft/callback?code=abc&state=attacker")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn microsoft_sign_in_rejects_other_domains(app: Application) -> laravel::Result<()> {
    configure_microsoft(true, None).await?;
    let _http = fake_microsoft("eve@evil.com");

    let (state, started) = start_sign_in(&app).await;

    app.get(format!("/auth/microsoft/callback?code=abc&state={state}"))
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    assert!(User::first_where(User::email.eq("eve@evil.com")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn microsoft_accounts_cannot_use_a_local_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", auth_source: "microsoft" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_client_secret_is_encrypted_and_never_shown(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/microsoft")
        .acting_as(&admin)
        .form([
            ("enabled", "1"),
            ("tenant_id", "11111111-2222-3333-4444-555555555555"),
            ("client_id", "client-123"),
            ("client_secret", "Top~Secret.Value.9z8y"),
        ])
        .await
        .assert_redirect();

    let settings = MicrosoftSettings::load().await?;
    assert!(settings.is_usable());
    assert!(!settings.client_secret.as_deref().unwrap().contains("Top~Secret"));
    assert_eq!(settings.client_secret()?.as_deref(), Some("Top~Secret.Value.9z8y"));

    app.get("/system/microsoft")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see("Top~Secret")
        .assert_see("9z8y");

    // A blank secret on the next save keeps the stored one.
    app.put("/system/microsoft")
        .acting_as(&admin)
        .form([
            ("enabled", "1"),
            ("tenant_id", "11111111-2222-3333-4444-555555555555"),
            ("client_id", "client-123"),
            ("client_secret", ""),
        ])
        .await
        .assert_redirect();
    assert_eq!(
        MicrosoftSettings::load().await?.client_secret()?.as_deref(),
        Some("Top~Secret.Value.9z8y")
    );

    let logged = LogEntry::query()
        .filter(LogEntry::event.eq("settings.updated"))
        .get()
        .await?;
    assert!(
        logged
            .iter()
            .all(|entry| !entry.context.as_ref().unwrap().to_string().contains("Top~Secret"))
    );

    Ok(())
}

#[laravel::test]
async fn multi_tenant_values_are_refused(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/microsoft")
        .from("/system/microsoft")
        .acting_as(&admin)
        .form([
            ("tenant_id", "common"),
            ("client_id", "client-123"),
            ("client_secret", "x"),
        ])
        .await
        .assert_redirect_back_with_errors(&["tenant_id"]);

    Ok(())
}
