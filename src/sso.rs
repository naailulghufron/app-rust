//! Microsoft Entra ID (Microsoft 365) single sign-on helpers. Credentials come from `.env`.

use crate::config::services::Microsoft;

fn config() -> Microsoft {
    laravel::config().section::<Microsoft>().clone()
}

fn present(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|value| !value.trim().is_empty())
}

/// Whether `MICROSOFT_CLIENT_ID` and `MICROSOFT_CLIENT_SECRET` are set.
pub fn microsoft_configured() -> bool {
    let config = config();
    present(&config.client_id) && present(&config.client_secret)
}

/// The configured tenant, `common` when unset.
pub fn microsoft_tenant() -> String {
    Some(config().tenant.trim().to_string())
        .filter(|tenant| !tenant.is_empty())
        .unwrap_or_else(|| "common".into())
}

/// A single-organization tenant only lets that organization's accounts in, so their email
/// addresses are managed by the organization's own administrators.
pub fn microsoft_single_tenant() -> bool {
    !matches!(microsoft_tenant().as_str(), "common" | "organizations" | "consumers")
}
