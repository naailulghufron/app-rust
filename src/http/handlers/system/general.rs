use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{GeneralSettings, LogEntry, SettingsGroup, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateGeneral {
    #[validate(required, max_length(100))]
    app_name: String,
    #[validate(max_length(150))]
    company_name: Option<String>,
    #[validate(required, max_length(64))]
    timezone: String,
    #[validate(required, one_of("d M Y", "Y-m-d", "d/m/Y", "m/d/Y", "d-m-Y"))]
    date_format: String,
    #[serde(default)]
    time_24h: bool,
    #[validate(required, min_value(0), max_value(1))]
    week_start: u8,
    #[validate(required, one_of("id-ID", "en-US", "en-GB", "de-DE", "ja-JP", "zh-CN"))]
    number_locale: String,
    #[validate(required, one_of("IDR", "USD", "EUR", "SGD", "JPY", "CNY", "GBP", "AUD", "MYR"))]
    currency: String,
}

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render(
        "System/General",
        props! { settings => GeneralSettings::load().await? },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateGeneral>,
) -> laravel::Result<Redirect> {
    if laravel::time::tz::TimeZone::get(&form.timezone).is_err() {
        laravel::validation::invalid!(timezone => "Choose a valid IANA time zone, like Asia/Jakarta.");
    }

    GeneralSettings {
        app_name: form.app_name,
        company_name: form.company_name.unwrap_or_default(),
        timezone: form.timezone,
        date_format: form.date_format,
        time_24h: form.time_24h,
        week_start: form.week_start,
        number_locale: form.number_locale,
        currency: form.currency,
    }
    .save()
    .await?;

    LogEntry::activity(Some(&user), "settings.updated", "Updated general settings").await?;
    inertia::flash("toast", "General settings saved.")?;

    Ok(Redirect::back())
}
