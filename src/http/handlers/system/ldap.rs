use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{LdapSettings, LogEntry, Role, SettingsGroup, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateLdap {
    #[serde(default)]
    enabled: bool,
    #[validate(max_length(253))]
    host: Option<String>,
    #[validate(required, min_value(1), max_value(65535))]
    port: u16,
    #[validate(required, one_of("none", "starttls", "ldaps"))]
    encryption: String,
    #[validate(max_length(500))]
    base_dn: Option<String>,
    #[validate(max_length(500))]
    bind_dn: Option<String>,
    /// Left blank to keep the saved password.
    #[validate(max_length(500))]
    bind_password: Option<String>,
    #[validate(required, max_length(1000))]
    user_filter: String,
    #[validate(required, max_length(100))]
    email_attribute: String,
    #[validate(required, max_length(100))]
    name_attribute: String,
    #[serde(default)]
    auto_create: bool,
    #[validate(exists(Role::id))]
    default_role_id: Option<u64>,
    #[validate(required, min_value(1), max_value(30))]
    timeout_seconds: u64,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = LdapSettings::load().await?;
    let has_bind_password = settings.bind_password.is_some();
    let mut shown = serde_json::to_value(&settings)?;
    shown["bindPassword"] = serde_json::Value::Null;

    Ok(inertia::render(
        "System/Ldap",
        props! {
            settings => shown,
            hasBindPassword => has_bind_password,
            roles => Role::query().order_by(Role::name).get().await?,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateLdap>,
) -> laravel::Result<Redirect> {
    let mut settings = LdapSettings::load().await?;

    if form.enabled && !form.user_filter.contains("{username}") {
        laravel::validation::invalid!(user_filter => "The filter must contain {username}.");
    }

    settings.enabled = form.enabled;
    settings.host = form.host.unwrap_or_default();
    settings.port = form.port;
    settings.encryption = form.encryption;
    settings.base_dn = form.base_dn.unwrap_or_default();
    settings.bind_dn = form.bind_dn.unwrap_or_default();
    settings.user_filter = form.user_filter;
    settings.email_attribute = form.email_attribute;
    settings.name_attribute = form.name_attribute;
    settings.auto_create = form.auto_create;
    settings.default_role_id = form.default_role_id;
    settings.timeout_seconds = form.timeout_seconds;
    if let Some(password) = form.bind_password.filter(|password| !password.is_empty()) {
        settings.set_bind_password(&password)?;
    }
    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated Active Directory / LDAP sign-in",
        json!({ "enabled": settings.enabled, "host": settings.host, "base_dn": settings.base_dn }),
    )
    .await?;
    inertia::flash("toast", "Directory settings saved.")?;

    Ok(Redirect::back())
}
