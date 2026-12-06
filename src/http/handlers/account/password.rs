use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{LogEntry, Notice, User, notify};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Security & sign-in, like Microsoft's "Security info" page: password, sign-in method and recent activity.
pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let activity = LogEntry::query()
        .filter(
            LogEntry::user_id.eq(user.id) & (LogEntry::event.like("auth.%") | LogEntry::event.eq("password.updated")),
        )
        .order_by(LogEntry::id.desc())
        .limit(10)
        .get()
        .await?;

    Ok(inertia::render("Account/Password", props! { activity }))
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    // Directory and Microsoft accounts change their password with their organization, not here.
    let local = auth.user().await?.is_some_and(|user| user.auth_source == "local");
    laravel::abort_unless(local, 403)?;

    auth.update_password(&form.password).await?;

    if let Some(mut user) = auth.user().await? {
        update!(user {
            must_change_password: false,
            password_changed_at: Some(laravel::now().timestamp())
        })
        .await?;
        LogEntry::activity(Some(&user), "password.updated", "Changed password").await?;
        notify(
            std::slice::from_ref(&user),
            Notice::new(
                "account.password_changed",
                "info",
                "Your password was changed",
                "Your password was just changed and your other sessions were signed out. If this wasn't you, contact IT now.",
            )
            .url("/profile/security"),
        )
        .await?;
    }

    inertia::flash("toast", "Password updated.")?;

    Ok(Redirect::back())
}
