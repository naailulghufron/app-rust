use app::models::{Attachment, Comment, LogEntry, Role, User};
use app::testing::user_with_role;
use laravel::http::client::Attachment as Upload;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_can_attach_download_and_remove_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;
    let user = User::factory().create().await?;

    app.post(format!("/records/users/{}/attachments", user.uuid))
        .acting_as(&admin)
        .header("accept", "application/json")
        .attach("file", Upload::from_data(b"%PDF-1.4 contract".to_vec(), "contract.pdf"))
        .await
        .assert_ok();

    let attachment = Attachment::first_where(Attachment::record_id.eq(user.id as i64))
        .await?
        .unwrap();
    assert_eq!(attachment.file_name, "contract.pdf");
    assert!(!attachment.path.contains("contract"), "stored under a random name");
    disk.assert_exists(&attachment.path).await;

    app.get(format!("/records/users/{}/attachments", user.uuid))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_json_path("data.0.file_name", "contract.pdf");

    app.get(format!("/attachments/{}", attachment.uuid))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "attachment");

    app.delete(format!("/attachments/{}", attachment.uuid))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_ok();
    disk.assert_missing(&attachment.path).await;

    Ok(())
}

#[laravel::test]
async fn dangerous_file_types_are_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;
    let user = User::factory().create().await?;

    for name in ["page.html", "image.svg", "script.js"] {
        app.post(format!("/records/users/{}/attachments", user.uuid))
            .acting_as(&admin)
            .header("accept", "application/json")
            .attach("file", Upload::from_data(b"<script>alert(1)</script>".to_vec(), name))
            .await
            .assert_status(422);
    }

    Ok(())
}

#[laravel::test]
async fn records_are_hidden_without_permission(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;
    let manager = user_with_role("Manager").await?;
    let user = User::factory().create().await?;

    app.get(format!("/records/users/{}/attachments", user.uuid))
        .acting_as(&viewer)
        .header("accept", "application/json")
        .await
        .assert_not_found();
    app.get(format!("/records/secrets/{}/history", user.id))
        .acting_as(&manager)
        .header("accept", "application/json")
        .await
        .assert_not_found();

    // Managers may view users but not edit them, so they can't upload.
    app.post(format!("/records/users/{}/attachments", user.uuid))
        .acting_as(&manager)
        .header("accept", "application/json")
        .attach("file", Upload::from_data(b"x".to_vec(), "a.pdf"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn viewers_of_a_record_can_comment_and_delete_their_own(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Manager").await?;
    let other = user_with_role("Manager").await?;
    let subject = User::factory().create().await?;

    app.post(format!("/records/users/{}/comments", subject.uuid))
        .acting_as(&manager)
        .json(json!({ "body": "Please confirm this account" }))
        .await
        .assert_ok();

    let comment = Comment::first_where(Comment::record_id.eq(subject.id as i64))
        .await?
        .unwrap();

    app.get(format!("/records/users/{}/comments", subject.uuid))
        .acting_as(&other)
        .header("accept", "application/json")
        .await
        .assert_json_path("data.0.body", "Please confirm this account")
        .assert_json_path("data.0.mine", false);

    // Another manager can't delete it: removing other people's comments needs users.edit.
    app.delete(format!("/comments/{}", comment.uuid))
        .acting_as(&other)
        .header("accept", "application/json")
        .await
        .assert_not_found();
    app.delete(format!("/comments/{}", comment.uuid))
        .acting_as(&manager)
        .header("accept", "application/json")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn record_history_comes_from_the_audit_log(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let role = Role::first_where(Role::name.eq("Manager")).await?.unwrap();
    LogEntry::activity_with(
        Some(&admin),
        "role.updated",
        "Updated role Manager",
        json!({ "role_id": role.id }),
    )
    .await?;
    LogEntry::activity_with(
        Some(&admin),
        "role.updated",
        "Updated another role",
        json!({ "role_id": role.id + 1000 }),
    )
    .await?;

    app.get(format!("/records/roles/{}/history", role.uuid))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.message", "Updated role Manager");

    Ok(())
}
