use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{LogEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit(_: Authenticated<User>) -> Page {
    inertia::render("Settings/Password", props! {})
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    if let Some(mut user) = auth.user().await? {
        update!(user {
            must_change_password: false,
            password_changed_at: Some(laravel::now().timestamp())
        })
        .await?;
        LogEntry::activity(Some(&user), "password.updated", "Changed password").await?;
    }

    inertia::flash("toast", "Password updated.")?;

    Ok(Redirect::back())
}
