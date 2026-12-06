use laravel::crypt;
use laravel::model::{create, model, update};
use std::net::IpAddr;

use laravel::time::{Timestamp, ZonedDateTime};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One JSON document per settings group, edited on the System Settings pages.
#[model]
pub struct Setting {
    pub id: u64,
    pub group: String,
    pub value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A typed settings group with defaults for anything not saved yet.
#[allow(async_fn_in_trait)]
pub trait SettingsGroup: Serialize + DeserializeOwned + Default {
    const GROUP: &'static str;

    async fn load() -> laravel::Result<Self> {
        let row = Setting::first_where(Setting::group.eq(Self::GROUP)).await?;

        Ok(row
            .and_then(|row| serde_json::from_value(row.value).ok())
            .unwrap_or_default())
    }

    async fn save(&self) -> laravel::Result<()> {
        let value = serde_json::to_value(self)?;

        match Setting::first_where(Setting::group.eq(Self::GROUP)).await? {
            Some(mut row) => update!(row { value }).await?,
            None => {
                create!(Setting {
                    group: Self::GROUP,
                    value
                })
                .await?;
            }
        }

        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GeneralSettings {
    pub app_name: String,
    pub company_name: String,
    pub timezone: String,
    /// A flatpickr-style token string: `d M Y`, `Y-m-d`, `d/m/Y` or `m/d/Y`.
    pub date_format: String,
    pub time_24h: bool,
    /// 0 = Sunday, 1 = Monday.
    pub week_start: u8,
    pub number_locale: String,
    pub currency: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        GeneralSettings {
            app_name: laravel::config().app.name.clone(),
            company_name: String::new(),
            timezone: "Asia/Jakarta".into(),
            date_format: "d M Y".into(),
            time_24h: true,
            week_start: 1,
            number_locale: "id-ID".into(),
            currency: "IDR".into(),
        }
    }
}

impl SettingsGroup for GeneralSettings {
    const GROUP: &'static str = "general";
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SecuritySettings {
    pub max_failed_logins: i32,
    pub lockout_minutes: i64,
    pub log_retention_days: i64,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        SecuritySettings {
            max_failed_logins: 5,
            lockout_minutes: 15,
            log_retention_days: 90,
        }
    }
}

impl SettingsGroup for SecuritySettings {
    const GROUP: &'static str = "security";
}

/// Single sign-on with Microsoft Entra ID (Microsoft 365), configured entirely in the UI.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MicrosoftSettings {
    pub enabled: bool,
    /// Directory (tenant) ID or verified domain. Multi-tenant values like `common` are refused.
    pub tenant_id: String,
    pub client_id: String,
    /// Encrypted with `APP_KEY`; never sent to the browser.
    pub client_secret: Option<String>,
    /// The last characters of the secret, so admins can tell which one is saved.
    pub client_secret_hint: Option<String>,
    /// When the secret expires in Entra (`YYYY-MM-DD`), to warn before sign-in breaks.
    pub secret_expires_on: Option<String>,
    /// Email domains allowed to sign in, e.g. `cabinindo.co.id`. Empty allows the whole tenant.
    pub allowed_domains: Vec<String>,
    pub auto_create: bool,
    pub default_role_id: Option<u64>,
}

impl SettingsGroup for MicrosoftSettings {
    const GROUP: &'static str = "microsoft";
}

impl MicrosoftSettings {
    pub fn allows(&self, email: &str) -> bool {
        let domain = email
            .rsplit_once('@')
            .map(|(_, domain)| domain.to_lowercase())
            .unwrap_or_default();

        self.allowed_domains.is_empty()
            || self
                .allowed_domains
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(&domain))
    }

    pub fn set_client_secret(&mut self, plain: &str) -> laravel::Result<()> {
        self.client_secret = Some(crypt::encrypt_string(plain)?);
        self.client_secret_hint = Some(
            plain
                .chars()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect(),
        );
        Ok(())
    }

    pub fn client_secret(&self) -> laravel::Result<Option<String>> {
        self.client_secret.as_deref().map(crypt::decrypt_string).transpose()
    }

    /// Everything needed to send users to Microsoft.
    pub fn is_configured(&self) -> bool {
        !self.tenant_id.trim().is_empty() && !self.client_id.trim().is_empty() && self.client_secret.is_some()
    }

    pub fn is_usable(&self) -> bool {
        self.enabled && self.is_configured()
    }
}

/// Outgoing email over SMTP, configured in the UI.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MailSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    /// `starttls`, `tls` (implicit, usually port 465) or `none`.
    pub encryption: String,
    pub username: String,
    /// Encrypted with `APP_KEY`; never sent to the browser.
    pub password: Option<String>,
    pub from_address: String,
    pub from_name: String,
    pub timeout_seconds: u64,
}

impl Default for MailSettings {
    fn default() -> Self {
        MailSettings {
            enabled: false,
            host: String::new(),
            port: 587,
            encryption: "starttls".into(),
            username: String::new(),
            password: None,
            from_address: String::new(),
            from_name: laravel::config().app.name.clone(),
            timeout_seconds: 10,
        }
    }
}

impl SettingsGroup for MailSettings {
    const GROUP: &'static str = "mail";
}

impl MailSettings {
    pub fn set_password(&mut self, plain: &str) -> laravel::Result<()> {
        self.password = Some(crypt::encrypt_string(plain)?);
        Ok(())
    }

    pub fn password(&self) -> laravel::Result<Option<String>> {
        self.password.as_deref().map(crypt::decrypt_string).transpose()
    }
}

/// Sign-in against Active Directory or another LDAP directory.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LdapSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    /// `none`, `starttls` or `ldaps`.
    pub encryption: String,
    pub base_dn: String,
    pub bind_dn: String,
    /// Encrypted with `APP_KEY`; never sent to the browser.
    pub bind_password: Option<String>,
    /// `{username}` is replaced with the escaped login name.
    pub user_filter: String,
    pub email_attribute: String,
    pub name_attribute: String,
    pub auto_create: bool,
    pub default_role_id: Option<u64>,
    pub timeout_seconds: u64,
}

impl Default for LdapSettings {
    fn default() -> Self {
        LdapSettings {
            enabled: false,
            host: String::new(),
            port: 389,
            encryption: "starttls".into(),
            base_dn: String::new(),
            bind_dn: String::new(),
            bind_password: None,
            user_filter:
                "(&(objectClass=user)(|(sAMAccountName={username})(userPrincipalName={username})(mail={username})))"
                    .into(),
            email_attribute: "mail".into(),
            name_attribute: "displayName".into(),
            auto_create: false,
            default_role_id: None,
            timeout_seconds: 5,
        }
    }
}

impl SettingsGroup for LdapSettings {
    const GROUP: &'static str = "ldap";
}

impl LdapSettings {
    pub fn set_bind_password(&mut self, plain: &str) -> laravel::Result<()> {
        self.bind_password = Some(crypt::encrypt_string(plain)?);
        Ok(())
    }

    pub fn bind_password(&self) -> laravel::Result<Option<String>> {
        self.bind_password.as_deref().map(crypt::decrypt_string).transpose()
    }

    pub fn url(&self) -> String {
        let scheme = if self.encryption == "ldaps" { "ldaps" } else { "ldap" };
        format!("{scheme}://{}:{}", self.host, self.port)
    }
}

/// Which addresses may reach the app, and when write requests are paused.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AccessSettings {
    /// Addresses or CIDR ranges. When not empty, only these may connect.
    pub ip_allowlist: Vec<String>,
    /// Addresses or CIDR ranges that are always refused, even when allowlisted.
    pub ip_blocklist: Vec<String>,
    pub freeze_windows: Vec<FreezeWindow>,
}

/// A recurring period, in the app's time zone, when POST/PUT/PATCH/DELETE requests are refused.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FreezeWindow {
    pub label: String,
    /// 0 = Sunday … 6 = Saturday. Empty means every day.
    pub days: Vec<i8>,
    /// `HH:MM`. A window whose end is before its start runs past midnight.
    pub from: String,
    pub to: String,
    /// `YYYY-MM-DD`, inclusive. Leave empty for no bound.
    pub starts_on: Option<String>,
    pub ends_on: Option<String>,
}

impl SettingsGroup for AccessSettings {
    const GROUP: &'static str = "access";
}

impl AccessSettings {
    pub fn allows_ip(&self, ip: IpAddr) -> bool {
        let listed = |list: &[String]| list.iter().any(|range| ip_in_range(ip, range));

        !listed(&self.ip_blocklist) && (self.ip_allowlist.is_empty() || listed(&self.ip_allowlist))
    }

    /// The freeze window covering `now` (already in the app's time zone), if any.
    pub fn active_freeze(&self, now: &ZonedDateTime) -> Option<&FreezeWindow> {
        let today = now.strftime("%Y-%m-%d").to_string();
        let yesterday = now
            .yesterday()
            .map(|day| day.strftime("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let weekday = now.weekday().to_sunday_zero_offset();
        let time = now.strftime("%H:%M").to_string();

        self.freeze_windows.iter().find(|window| {
            let starts_today = window.runs_on(&today, weekday);
            let started_yesterday = window.runs_on(&yesterday, (weekday + 6) % 7);

            if window.from <= window.to {
                starts_today && window.from <= time && time < window.to
            } else {
                (starts_today && time >= window.from) || (started_yesterday && time < window.to)
            }
        })
    }
}

impl FreezeWindow {
    fn runs_on(&self, date: &str, weekday: i8) -> bool {
        (self.days.is_empty() || self.days.contains(&weekday))
            && self.starts_on.as_deref().is_none_or(|start| start <= date)
            && self.ends_on.as_deref().is_none_or(|end| date <= end)
    }
}

/// Parses `203.0.113.5` or `10.0.0.0/8` style entries.
pub fn parse_ip_range(range: &str) -> Option<(IpAddr, u8)> {
    let (address, prefix) = match range.trim().split_once('/') {
        Some((address, prefix)) => (address.parse::<IpAddr>().ok()?, Some(prefix.parse::<u8>().ok()?)),
        None => (range.trim().parse::<IpAddr>().ok()?, None),
    };
    let width = if address.is_ipv4() { 32 } else { 128 };
    let prefix = prefix.unwrap_or(width);

    (prefix <= width).then_some((address, prefix))
}

fn ip_in_range(ip: IpAddr, range: &str) -> bool {
    let Some((network, prefix)) = parse_ip_range(range) else {
        return false;
    };

    match (canonical(ip), canonical(network)) {
        (IpAddr::V4(ip), IpAddr::V4(network)) => {
            masked(u32::from(ip).into(), prefix, 32) == masked(u32::from(network).into(), prefix, 32)
        }
        (IpAddr::V6(ip), IpAddr::V6(network)) => {
            masked(u128::from(ip), prefix, 128) == masked(u128::from(network), prefix, 128)
        }
        _ => false,
    }
}

/// IPv4 clients reaching a dual-stack socket show up as `::ffff:a.b.c.d`.
fn canonical(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 => v4,
    }
}

fn masked(bits: u128, prefix: u8, width: u8) -> u128 {
    match prefix {
        0 => 0,
        _ => bits >> (width - prefix),
    }
}
