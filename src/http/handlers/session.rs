use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::{LOCKOUT_MINUTES, LogEntry, MAX_FAILED_LOGINS, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let ip = login.request().ip().to_string();
    let key = format!("login:{}|{ip}", login.email);

    rate_limit::check(&key, limit).await??;

    let account = User::first_where(User::email.eq(&login.email)).await?;

    if let Some(account) = account.as_ref().filter(|account| account.is_locked()) {
        LogEntry::activity_warning(
            Some(account),
            "auth.locked_attempt",
            "Login attempt on a locked account",
        )
        .await?;
        invalid!(email => format!("Too many failed attempts. Try again in {LOCKOUT_MINUTES} minutes or ask an administrator to unlock the account."));
    }

    let Some(mut user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        if let Some(account) = account {
            record_failure(account).await?;
        } else {
            LogEntry::activity_warning(None, "auth.failed", format!("Failed login for unknown {}", login.email))
                .await?;
        }
        invalid!(email => "These credentials do not match our records.");
    };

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

    let now = laravel::now().timestamp();
    update!(user {
        failed_login_attempts: 0,
        locked_until: None::<Timestamp>,
        last_login_at: Some(now),
        last_login_ip: Some(&ip),
    })
    .await?;
    LogEntry::activity_with(Some(&user), "auth.login", "Logged in", json!({ "ip": ip })).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Counts a wrong password and locks the account once it reaches the limit.
async fn record_failure(mut account: User) -> laravel::Result<()> {
    let attempts = account.failed_login_attempts + 1;

    if attempts >= MAX_FAILED_LOGINS {
        let until = laravel::now().plus(LOCKOUT_MINUTES.minutes()).timestamp();
        update!(account {
            failed_login_attempts: 0,
            locked_until: Some(until)
        })
        .await?;
        LogEntry::activity_warning(
            Some(&account),
            "auth.locked",
            format!("Account locked for {LOCKOUT_MINUTES} minutes after {MAX_FAILED_LOGINS} failed logins"),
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
            format!("Failed login ({attempts}/{MAX_FAILED_LOGINS})"),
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
