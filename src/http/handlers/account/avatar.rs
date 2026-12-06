use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;

use crate::avatars;
use crate::models::{LogEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadAvatar {
    #[validate(required, mimes("jpeg", "png", "webp"), max_kilobytes(2048))]
    pub photo: UploadedFile,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UploadAvatar>,
) -> laravel::Result<Redirect> {
    avatars::replace(&mut user, &form.photo).await?;

    LogEntry::activity(Some(&user), "profile.avatar_changed", "Changed profile photo").await?;
    inertia::flash("toast", "Photo updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    avatars::remove(&mut user).await?;

    LogEntry::activity(Some(&user), "profile.avatar_removed", "Removed profile photo").await?;
    inertia::flash("toast", "Photo removed.")?;

    Ok(Redirect::back())
}
