use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};

use crate::models::{AccessSettings, FreezeWindow, LogEntry, SettingsGroup, User, parse_ip_range};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccess {
    #[validate(max_items(500), each(max_length(64)))]
    #[serde(default)]
    ip_allowlist: Vec<String>,
    #[validate(max_items(500), each(max_length(64)))]
    #[serde(default)]
    ip_blocklist: Vec<String>,
    #[validate(max_items(50))]
    #[serde(default)]
    freeze_windows: Vec<FreezeWindowInput>,
}

#[laravel::input]
pub struct FreezeWindowInput {
    #[validate(required, max_length(100))]
    label: String,
    #[validate(max_items(7), distinct, each(min_value(0), max_value(6)))]
    #[serde(default)]
    days: Vec<i8>,
    #[validate(required, date_format("%H:%M"))]
    from: String,
    #[validate(required, date_format("%H:%M"))]
    to: String,
    #[validate(date)]
    starts_on: Option<String>,
    #[validate(date)]
    ends_on: Option<String>,
}

pub async fn edit(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "System/Access",
        props! { settings => AccessSettings::load().await?, yourIp => request.ip().to_string() },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<UpdateAccess>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let mut errors = InvalidInput::new();
    for (field, list) in [
        ("ip_allowlist", &form.ip_allowlist),
        ("ip_blocklist", &form.ip_blocklist),
    ] {
        for (index, range) in list.iter().enumerate() {
            if parse_ip_range(range).is_none() {
                errors.add(
                    format!("{field}.{index}"),
                    "Enter an IP address or CIDR range, like 10.0.0.0/8.",
                );
            }
        }
    }
    for (index, window) in form.freeze_windows.iter().enumerate() {
        if window.from == window.to {
            errors.add(
                format!("freeze_windows.{index}.to"),
                "The end time must differ from the start time.",
            );
        }
        if let (Some(start), Some(end)) = (&window.starts_on, &window.ends_on)
            && end < start
        {
            errors.add(
                format!("freeze_windows.{index}.ends_on"),
                "The end date must not be before the start date.",
            );
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let settings = AccessSettings {
        ip_allowlist: clean(form.ip_allowlist),
        ip_blocklist: clean(form.ip_blocklist),
        freeze_windows: form
            .freeze_windows
            .into_iter()
            .map(|window| FreezeWindow {
                label: window.label,
                days: window.days,
                from: window.from,
                to: window.to,
                starts_on: window.starts_on.filter(|date| !date.is_empty()),
                ends_on: window.ends_on.filter(|date| !date.is_empty()),
            })
            .collect(),
    };

    // Saving rules that lock out the admin making the change would need database access to undo.
    if !settings.allows_ip(request.ip()) {
        laravel::validation::invalid!(ip_allowlist => format!("These rules would block your own address ({}).", request.ip()));
    }

    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated access restrictions",
        serde_json::to_value(&settings)?,
    )
    .await?;
    inertia::flash("toast", "Access restrictions saved.")?;

    Ok(Redirect::back())
}

fn clean(list: Vec<String>) -> Vec<String> {
    let mut list: Vec<String> = list.into_iter().map(|range| range.trim().to_string()).collect();
    list.sort();
    list.dedup();
    list
}
