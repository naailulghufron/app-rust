//! Sign-in against Active Directory or another LDAP directory.

use std::time::Duration;

use ldap3::{Ldap, LdapConnAsync, LdapConnSettings, Scope, SearchEntry, ldap_escape};

use crate::models::LdapSettings;

pub struct DirectoryUser {
    pub dn: String,
    pub email: Option<String>,
    pub name: Option<String>,
}

/// Finds the user with the service account, then binds as them to check the password.
/// Returns `None` for an unknown user or a wrong password.
pub async fn authenticate(
    settings: &LdapSettings,
    username: &str,
    password: &str,
) -> laravel::Result<Option<DirectoryUser>> {
    // An empty password makes many directories perform an anonymous bind, which "succeeds".
    if username.trim().is_empty() || password.is_empty() {
        return Ok(None);
    }

    let mut ldap = connect(settings).await?;
    bind_service_account(&mut ldap, settings).await?;

    let Some(user) = find(&mut ldap, settings, username).await? else {
        ldap.unbind().await.ok();
        return Ok(None);
    };

    let authenticated = ldap
        .simple_bind(&user.dn, password)
        .await
        .map(|result| result.rc == 0)
        .unwrap_or(false);
    ldap.unbind().await.ok();

    Ok(authenticated.then_some(user))
}

/// Checks the connection and the service account, and counts users matching the filter's shape.
pub async fn test(settings: &LdapSettings) -> laravel::Result<String> {
    let mut ldap = connect(settings).await?;
    bind_service_account(&mut ldap, settings).await?;

    let filter = settings.user_filter.replace("{username}", "*");
    let (entries, _) = ldap
        .with_timeout(timeout(settings))
        .search(&settings.base_dn, Scope::Subtree, &filter, vec!["1.1"])
        .await
        .map_err(error)?
        .success()
        .map_err(error)?;
    ldap.unbind().await.ok();

    Ok(format!(
        "Connected to {} and found {} matching account(s).",
        settings.url(),
        entries.len()
    ))
}

async fn connect(settings: &LdapSettings) -> laravel::Result<Ldap> {
    if settings.host.trim().is_empty() || settings.base_dn.trim().is_empty() {
        return Err(laravel::Error::msg("Set the directory host and base DN first."));
    }

    let connection = LdapConnSettings::new()
        .set_conn_timeout(timeout(settings))
        .set_starttls(settings.encryption == "starttls");
    let (conn, ldap) = LdapConnAsync::with_settings(connection, &settings.url())
        .await
        .map_err(error)?;
    ldap3::drive!(conn);

    Ok(ldap)
}

async fn bind_service_account(ldap: &mut Ldap, settings: &LdapSettings) -> laravel::Result<()> {
    let password = settings.bind_password()?.unwrap_or_default();
    if settings.bind_dn.is_empty() || password.is_empty() {
        return Err(laravel::Error::msg(
            "Set the bind DN and bind password of the service account.",
        ));
    }

    ldap.with_timeout(timeout(settings))
        .simple_bind(&settings.bind_dn, &password)
        .await
        .map_err(error)?
        .success()
        .map_err(|_| laravel::Error::msg("The directory rejected the service account's bind DN or password."))?;

    Ok(())
}

async fn find(ldap: &mut Ldap, settings: &LdapSettings, username: &str) -> laravel::Result<Option<DirectoryUser>> {
    // Escaping stops a login name like `*)(uid=*` from rewriting the filter (LDAP injection).
    let filter = settings.user_filter.replace("{username}", &ldap_escape(username));
    let attributes = vec![settings.email_attribute.as_str(), settings.name_attribute.as_str()];

    let (entries, _) = ldap
        .with_timeout(timeout(settings))
        .search(&settings.base_dn, Scope::Subtree, &filter, attributes)
        .await
        .map_err(error)?
        .success()
        .map_err(error)?;

    // Zero or several matches are both treated as "unknown" so a vague filter can't pick the wrong person.
    let [entry] = entries.as_slice() else {
        return Ok(None);
    };
    let entry = SearchEntry::construct(entry.clone());
    let first = |attribute: &str| entry.attrs.get(attribute).and_then(|values| values.first()).cloned();

    Ok(Some(DirectoryUser {
        email: first(&settings.email_attribute).map(|email| email.to_lowercase()),
        name: first(&settings.name_attribute),
        dn: entry.dn,
    }))
}

fn timeout(settings: &LdapSettings) -> Duration {
    Duration::from_secs(settings.timeout_seconds.clamp(1, 30))
}

fn error(error: ldap3::LdapError) -> laravel::Error {
    laravel::Error::msg(format!("Directory error: {error}"))
}
