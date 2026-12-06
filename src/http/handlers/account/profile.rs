use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{LogEntry, User};

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
}

pub async fn edit(_: Authenticated<User>) -> Page {
    inertia::render("Account/Profile", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    // The organization's directory owns the email of SSO and directory accounts.
    if user.auth_source != "local" && input.email != user.email {
        laravel::validation::invalid!(email => "Your email is managed by your organization.");
    }

    update!(user { ..input }).await?;
    LogEntry::activity(Some(&user), "profile.updated", "Updated profile").await?;

    inertia::flash("toast", "Profile updated.")?;

    Ok(Redirect::back())
}
