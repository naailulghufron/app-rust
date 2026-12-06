use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{LogEntry, MicrosoftSettings, Role, SettingsGroup, User};
use crate::sso;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMicrosoft {
    #[serde(default)]
    enabled: bool,
    #[validate(max_length(100))]
    tenant_id: Option<String>,
    #[validate(max_length(100))]
    client_id: Option<String>,
    /// Write-only: blank keeps the saved secret.
    #[validate(max_length(500))]
    client_secret: Option<String>,
    #[validate(date)]
    secret_expires_on: Option<String>,
    #[serde(default)]
    #[validate(max_items(20), each(max_length(253)))]
    allowed_domains: Vec<String>,
    #[serde(default)]
    auto_create: bool,
    #[validate(exists(Role::id))]
    default_role_id: Option<u64>,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = MicrosoftSettings::load().await?;

    Ok(inertia::render(
        "System/Microsoft",
        props! {
            settings => json!({
                "enabled": settings.enabled,
                "tenantId": settings.tenant_id,
                "clientId": settings.client_id,
                "secretExpiresOn": settings.secret_expires_on,
                "allowedDomains": settings.allowed_domains,
                "autoCreate": settings.auto_create,
                "defaultRoleId": settings.default_role_id,
            }),
            // The secret itself never leaves the server; only whether one is saved and its last characters.
            secretHint => settings.client_secret.as_ref().and(settings.client_secret_hint.clone()),
            roles => Role::query().order_by(Role::name).get().await?,
            callback => sso::callback_url(),
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateMicrosoft>,
) -> laravel::Result<Redirect> {
    let mut settings = MicrosoftSettings::load().await?;
    let tenant = form.tenant_id.unwrap_or_default().trim().to_lowercase();

    if sso::MULTI_TENANT.contains(&tenant.as_str()) {
        invalid!(tenant_id => "Enter your organization's tenant ID or domain. Multi-tenant values would let any organization sign in.");
    }

    let secret_changed = form
        .client_secret
        .as_deref()
        .is_some_and(|secret| !secret.trim().is_empty());
    if let Some(secret) = form.client_secret.filter(|secret| !secret.trim().is_empty()) {
        settings.set_client_secret(secret.trim())?;
    }

    settings.tenant_id = tenant;
    settings.client_id = form.client_id.unwrap_or_default().trim().to_string();
    settings.secret_expires_on = form.secret_expires_on.filter(|date| !date.is_empty());
    settings.allowed_domains = form
        .allowed_domains
        .iter()
        .map(|domain| domain.trim().trim_start_matches('@').to_lowercase())
        .filter(|domain| !domain.is_empty())
        .collect();
    settings.auto_create = form.auto_create;
    settings.default_role_id = form.default_role_id;
    settings.enabled = form.enabled;

    if settings.enabled && !settings.is_configured() {
        invalid!(enabled => "Fill in the tenant ID, client ID and client secret before enabling sign-in.");
    }

    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated Microsoft 365 sign-in",
        json!({
            "enabled": settings.enabled,
            "tenant_id": settings.tenant_id,
            "client_id": settings.client_id,
            "client_secret_changed": secret_changed,
            "allowed_domains": settings.allowed_domains,
        }),
    )
    .await?;
    inertia::flash("toast", "Microsoft 365 settings saved.")?;

    Ok(Redirect::back())
}
