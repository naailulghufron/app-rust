use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::directory::{self, DirectoryUser};
use crate::http::handlers::dashboard;
use crate::models::{
    LdapSettings, LogEntry, MicrosoftSettings, Notice, Role, SecuritySettings, SettingsGroup, User, notify,
};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    /// An email address, or a directory login name when Active Directory sign-in is on.
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Page> {
    let microsoft = MicrosoftSettings::load().await?.is_usable();
    let directory = LdapSettings::load().await?.enabled;

    Ok(inertia::render("auth/Login", props! { microsoft, directory }))
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let ip = login.request().ip().to_string();
    let key = format!("login:{}|{ip}", login.email);
    let security = SecuritySettings::load().await?;

    rate_limit::check(&key, limit).await??;

    let account = User::first_where(User::email.eq(&login.email)).await?;

    if let Some(account) = account.as_ref().filter(|account| account.is_locked()) {
        LogEntry::activity_warning(
            Some(account),
            "auth.locked_attempt",
            "Login attempt on a locked account",
        )
        .await?;
        invalid!(email => format!(
            "Too many failed attempts. Try again in {} minutes or ask an administrator to unlock the account.",
            security.lockout_minutes
        ));
    }

    let verified = match account.as_ref().map(|account| account.auth_source.as_str()) {
        Some("microsoft") => invalid!(email => "This account signs in with Microsoft. Use the Microsoft button."),
        Some("local") => auth.validate(&login.email, &login.password).await?,
        // Directory accounts, and names this app doesn't know yet, are checked against AD/LDAP.
        _ => directory_login(&login.email, login.password.as_str()).await?,
    };

    let Some(mut user) = verified else {
        rate_limit::hit(&key, limit).await?;
        match account {
            Some(account) => record_failure(account, &security).await?,
            None => {
                LogEntry::activity_warning(None, "auth.failed", format!("Failed login for unknown {}", login.email))
                    .await?
            }
        }
        invalid!(email => "These credentials do not match our records.");
    };

    if user.is_locked() {
        invalid!(email => "This account is locked. Ask an administrator to unlock it.");
    }

    if !user.is_active {
        LogEntry::activity_warning(
            Some(&user),
            "auth.disabled_attempt",
            "Login attempt on a disabled account",
        )
        .await?;
        invalid!(email => "This account is disabled. Contact an administrator.");
    }

    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;
    record_login(&mut user, &ip).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Stamps a successful sign-in, whichever way the user proved who they are.
pub async fn record_login(user: &mut User, ip: &str) -> laravel::Result<()> {
    update!(user {
        failed_login_attempts: 0,
        locked_until: None::<Timestamp>,
        last_login_at: Some(laravel::now().timestamp()),
        last_login_ip: Some(ip),
    })
    .await?;

    LogEntry::activity_with(
        Some(user),
        "auth.login",
        format!("Logged in ({})", user.auth_source),
        json!({ "ip": ip }),
    )
    .await
}

async fn directory_login(username: &str, password: &str) -> laravel::Result<Option<User>> {
    let settings = LdapSettings::load().await?;
    if !settings.enabled {
        return Ok(None);
    }

    let found = match directory::authenticate(&settings, username, password).await {
        Ok(found) => found,
        Err(error) => {
            // A directory outage must not look like a wrong password to the user, nor lock accounts.
            tracing::error!(%error, "directory sign-in failed");
            LogEntry::activity_warning(None, "auth.directory_error", error.to_string()).await?;
            invalid!(email => "The company directory is unreachable. Try again later.");
        }
    };

    let Some(found) = found else { return Ok(None) };

    let existing = match User::first_where(User::auth_source.eq("ldap") & User::external_id.eq(&found.dn)).await? {
        Some(user) => Some(user),
        None => match &found.email {
            Some(email) => User::first_where(User::email.eq(email) & User::auth_source.eq("ldap")).await?,
            None => None,
        },
    };

    match existing {
        Some(user) => Ok(Some(user)),
        None if settings.auto_create => provision(&found, &settings).await.map(Some),
        None => {
            LogEntry::activity_warning(
                None,
                "auth.directory_unknown",
                format!("{username} is in the directory but has no account here"),
            )
            .await?;
            invalid!(email => "Your directory account has no access to this application. Ask an administrator.");
        }
    }
}

/// Creates a local account for a directory user on first sign-in. Its password lives in the directory.
async fn provision(found: &DirectoryUser, settings: &LdapSettings) -> laravel::Result<User> {
    let Some(email) = &found.email else {
        invalid!(email => "Your directory account has no email address, so an account can't be created.");
    };

    let user = create!(User {
        name: found.name.as_deref().unwrap_or(email),
        email,
        email_verified_at: Some(laravel::now().timestamp()),
        password: laravel::str::random(64),
        auth_source: "ldap",
        external_id: Some(&found.dn),
    })
    .await?;

    if let Some(role) = settings.default_role_id
        && Role::find(role).await?.is_some()
    {
        user.roles().attach(role).await?;
    }

    LogEntry::activity_with(
        None,
        "user.provisioned",
        format!("Created {email} from the directory"),
        json!({ "user_id": user.id, "source": "ldap" }),
    )
    .await?;

    Ok(user)
}

/// Counts a wrong password and locks the account once it reaches the limit.
async fn record_failure(mut account: User, security: &SecuritySettings) -> laravel::Result<()> {
    let attempts = account.failed_login_attempts + 1;

    if attempts >= security.max_failed_logins {
        let until = laravel::now().plus(security.lockout_minutes.minutes()).timestamp();
        update!(account {
            failed_login_attempts: 0,
            locked_until: Some(until)
        })
        .await?;
        notify(
            std::slice::from_ref(&account),
            Notice::new(
                "account.locked",
                "danger",
                "Your account was locked",
                format!(
                    "{attempts} wrong passwords were entered for your account, so it is locked for {} minutes. \
                     If this wasn't you, change your password and tell IT.",
                    security.lockout_minutes
                ),
            )
            .url("/profile/security"),
        )
        .await?;
        LogEntry::activity_warning(
            Some(&account),
            "auth.locked",
            format!(
                "Account locked for {} minutes after {attempts} failed logins",
                security.lockout_minutes
            ),
        )
        .await
    } else {
        update!(account {
            failed_login_attempts: attempts
        })
        .await?;
        LogEntry::activity_warning(
            Some(&account),
            "auth.failed",
            format!("Failed login ({attempts}/{})", security.max_failed_logins),
        )
        .await
    }
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        LogEntry::activity(Some(&user), "auth.logout", "Logged out").await?;
    }

    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
