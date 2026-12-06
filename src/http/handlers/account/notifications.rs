use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{KINDS, MailSettings, SettingsGroup, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePreferences {
    /// The kinds the user wants by email; every other known kind is turned off.
    #[serde(default)]
    #[validate(max_items(50))]
    email: Vec<String>,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let kinds: Vec<_> = KINDS
        .iter()
        .map(|kind| json!({ "kind": kind, "email": user.wants_email(kind.key) }))
        .collect();

    Ok(inertia::render(
        "Account/Notifications",
        props! { kinds, emailEnabled => MailSettings::load().await?.enabled },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePreferences>,
) -> laravel::Result<Redirect> {
    let preferences: BTreeMap<&str, bool> = KINDS
        .iter()
        .map(|kind| (kind.key, form.email.iter().any(|key| key == kind.key)))
        .collect();

    update!(user {
        notification_preferences: Some(json!(preferences))
    })
    .await?;
    inertia::flash("toast", "Notification preferences saved.")?;

    Ok(Redirect::back())
}
