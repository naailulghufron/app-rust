use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde_json::json;

use crate::avatars;
use crate::http::handlers::account::avatar::UploadAvatar;
use crate::models::{LogEntry, User};

/// Any signed-in user may see a colleague's photo; that is the point of having one.
pub async fn show(_: Authenticated<User>, user: User) -> laravel::Result<FileResponse> {
    let Some(name) = user.avatar else {
        laravel::abort!(404);
    };

    storage::response(&format!("avatars/{name}"))
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UploadAvatar>,
) -> laravel::Result<Redirect> {
    avatars::replace(&mut user, &form.photo).await?;

    LogEntry::activity_with(
        Some(&admin),
        "user.avatar_changed",
        format!("Changed the photo of {}", user.email),
        json!({ "user_id": user.id }),
    )
    .await?;
    inertia::flash("toast", "Photo updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    avatars::remove(&mut user).await?;

    LogEntry::activity_with(
        Some(&admin),
        "user.avatar_removed",
        format!("Removed the photo of {}", user.email),
        json!({ "user_id": user.id }),
    )
    .await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(Redirect::back())
}
