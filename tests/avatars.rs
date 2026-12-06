use app::models::User;
use app::testing::user_with_role;
use laravel::http::client::Attachment as Upload;
use laravel::storage;
use laravel::testing::prelude::*;

/// The smallest valid PNG: a 1×1 transparent pixel.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49,
    0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[laravel::test]
async fn users_can_upload_and_remove_their_photo(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user_with_role("Viewer").await?;
    let colleague = user_with_role("Viewer").await?;

    app.post("/profile/avatar")
        .from("/profile")
        .acting_as(&user)
        .attach("photo", Upload::from_data(PNG.to_vec(), "me.png"))
        .await
        .assert_redirect_to("/profile");

    let avatar = User::find(user.id).await?.unwrap().avatar.expect("photo saved");
    assert!(avatar.ends_with(".png") && !avatar.contains("me"));
    disk.assert_exists(&format!("avatars/{avatar}")).await;

    app.get(format!("/users/{}/avatar", user.uuid))
        .acting_as(&colleague)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "image/png");

    let user = User::find(user.id).await?.unwrap();
    app.delete("/profile/avatar")
        .from("/profile")
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(User::find(user.id).await?.unwrap().avatar.is_none());
    disk.assert_missing(&format!("avatars/{avatar}")).await;

    Ok(())
}

#[laravel::test]
async fn files_that_are_not_photos_are_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = user_with_role("Viewer").await?;

    for (bytes, name) in [
        (b"<svg onload=alert(1)>".to_vec(), "x.svg"),
        (b"<script>alert(1)</script>".to_vec(), "renamed.png"),
    ] {
        app.post("/profile/avatar")
            .from("/profile")
            .acting_as(&user)
            .attach("photo", Upload::from_data(bytes, name))
            .await
            .assert_redirect_back_with_errors(&["photo"]);
    }

    assert!(User::find(user.id).await?.unwrap().avatar.is_none());

    Ok(())
}

#[laravel::test]
async fn only_user_editors_can_change_someone_elses_photo(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let viewer = user_with_role("Viewer").await?;
    let admin = user_with_role("Admin").await?;
    let target = User::factory().create().await?;

    app.post(format!("/users/{}/avatar", target.uuid))
        .acting_as(&viewer)
        .attach("photo", Upload::from_data(PNG.to_vec(), "x.png"))
        .await
        .assert_forbidden();

    app.post(format!("/users/{}/avatar", target.uuid))
        .from(&format!("/users/{}/edit", target.uuid))
        .acting_as(&admin)
        .attach("photo", Upload::from_data(PNG.to_vec(), "x.png"))
        .await
        .assert_redirect();
    assert!(User::find(target.id).await?.unwrap().avatar.is_some());

    Ok(())
}
