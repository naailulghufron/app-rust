//! Profile photos, so people can recognise each other in lists, menus and the audit trail.

use laravel::http::UploadedFile;
use laravel::model::update;
use laravel::storage;

use crate::models::User;

/// Replaces the user's photo with an uploaded JPEG, PNG or WebP (already checked by the `mimes` rule).
pub async fn replace(user: &mut User, file: &UploadedFile) -> laravel::Result<()> {
    let bytes = file.bytes().await?;
    let extension = match bytes.get(..4) {
        Some([0x89, b'P', b'N', b'G']) => "png",
        Some([b'R', b'I', b'F', b'F']) => "webp",
        _ => "jpg",
    };

    let name = format!("{}.{extension}", laravel::str::random(32));
    storage::put(&format!("avatars/{name}"), bytes).await?;
    remove(user).await?;
    update!(user { avatar: Some(name) }).await?;

    Ok(())
}

pub async fn remove(user: &mut User) -> laravel::Result<()> {
    if let Some(old) = user.avatar.clone() {
        storage::delete(&format!("avatars/{old}")).await?;
        update!(user { avatar: None::<String> }).await?;
    }

    Ok(())
}
