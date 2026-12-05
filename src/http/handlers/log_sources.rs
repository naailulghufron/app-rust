use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::log_sources;
use crate::models::{LogEntry, LogSource, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreLogSource {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let sources = LogSource::query().order_by(LogSource::name).get().await?;

    Ok(inertia::render("Logs/Sources", props! { sources }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreLogSource>,
) -> laravel::Result<Redirect> {
    if LogSource::query()
        .filter(LogSource::name.eq(&form.name))
        .exists()
        .await?
    {
        invalid!(name => "A source with this name already exists.");
    }

    let (source, key) = LogSource::register(&form.name, form.description.as_deref()).await?;

    LogEntry::activity_with(
        Some(&user),
        "log_source.created",
        format!("Created log source {}", source.name),
        json!({ "log_source_id": source.id }),
    )
    .await?;

    inertia::flash("apiKey", json!({ "source": source.name, "key": key }))?;

    Ok(redirect!(log_sources::index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, log_source: LogSource) -> laravel::Result<Redirect> {
    let name = log_source.name.clone();
    log_source.delete().await?;

    LogEntry::activity_warning(
        Some(&user),
        "log_source.deleted",
        format!("Deleted log source {name} and its logs"),
    )
    .await?;

    inertia::flash("toast", "Log source deleted.")?;

    Ok(redirect!(log_sources::index))
}
