use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{LogEntry, MicrosoftSettings, Role, SettingsGroup, User};
use crate::sso;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMicrosoft {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    #[validate(max_items(20), each(max_length(253)))]
    allowed_domains: Vec<String>,
    #[serde(default)]
    auto_create: bool,
    #[validate(exists(Role::id))]
    default_role_id: Option<u64>,
}

pub async fn edit() -> laravel::Result<Page> {
    let callback = format!(
        "{}/auth/microsoft/callback",
        laravel::config().app.url.trim_end_matches('/')
    );

    Ok(inertia::render(
        "System/Microsoft",
        props! {
            settings => MicrosoftSettings::load().await?,
            roles => Role::query().order_by(Role::name).get().await?,
            configured => sso::microsoft_configured(),
            tenant => sso::microsoft_tenant(),
            singleTenant => sso::microsoft_single_tenant(),
            callback => callback,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateMicrosoft>,
) -> laravel::Result<Redirect> {
    let settings = MicrosoftSettings {
        enabled: form.enabled,
        allowed_domains: form
            .allowed_domains
            .iter()
            .map(|domain| domain.trim().trim_start_matches('@').to_lowercase())
            .filter(|domain| !domain.is_empty())
            .collect(),
        auto_create: form.auto_create,
        default_role_id: form.default_role_id,
    };
    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated Microsoft 365 sign-in",
        json!(serde_json::to_value(&settings)?),
    )
    .await?;
    inertia::flash("toast", "Microsoft 365 settings saved.")?;

    Ok(Redirect::back())
}
