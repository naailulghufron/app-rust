use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::backups;
use crate::http::handlers::backups as routes;
use crate::models::{LogEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadBackup {
    #[validate(required, extensions("gz"), max_kilobytes(16384))]
    file: UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UploadBackup>,
) -> laravel::Result<Redirect> {
    let name = format!(
        "uploaded-{}.json.gz",
        laravel::now().timestamp().strftime("%Y%m%d-%H%M%S")
    );

    if !form.file.client_name().ends_with(".json.gz") {
        invalid!(file => "Upload a .json.gz file created by this app.");
    }

    form.file.store_as(backups::DIRECTORY, &name).await?;

    LogEntry::activity(Some(&user), "backup.uploaded", format!("Uploaded backup {name}")).await?;
    inertia::flash("toast", format!("Uploaded as {name}. Restore it from the list."))?;

    Ok(redirect!(routes::index))
}
