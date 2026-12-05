use app::testing::user_with_role;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn backups_require_permission(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Manager").await?;

    app.get("/backups").acting_as(&manager).await.assert_forbidden();
    app.post("/backups").acting_as(&manager).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_create_and_list_a_backup(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;

    app.post("/backups")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/backups");

    let files: Vec<String> = laravel::stream::TryStreamExt::try_collect(storage::files("backups")?).await?;
    assert_eq!(files.len(), 1);
    disk.assert_exists(&files[0]).await;

    app.get("/backups")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("backup-");

    Ok(())
}

#[laravel::test]
async fn admins_can_download_and_delete_a_backup(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;
    storage::put("backups/backup-20260101-000000.json.gz", "data").await?;

    app.get("/backups/backup-20260101-000000.json.gz")
        .acting_as(&admin)
        .await
        .assert_ok();

    app.delete("/backups/backup-20260101-000000.json.gz")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/backups");
    disk.assert_missing("backups/backup-20260101-000000.json.gz").await;

    Ok(())
}

#[laravel::test]
async fn backup_names_cannot_escape_the_directory(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = user_with_role("Super Admin").await?;

    app.get("/backups/..%2F.env").acting_as(&admin).await.assert_not_found();
    app.get("/backups/notes.txt").acting_as(&admin).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn uploads_are_stored_but_not_restored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = user_with_role("Admin").await?;

    app.post("/backups/uploads")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(b"\x1f\x8b fake".to_vec(), "old.json.gz"))
        .await
        .assert_redirect_to("/backups");

    let files: Vec<String> = laravel::stream::TryStreamExt::try_collect(storage::files("backups")?).await?;
    assert!(files[0].starts_with("backups/uploaded-"));
    disk.assert_exists(&files[0]).await;

    Ok(())
}

#[laravel::test]
async fn only_super_admins_may_restore(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = create!(app::models::User::factory() { password: "password" }).await?;
    admin.assign_role("Admin").await?;
    storage::put("backups/backup-20260101-000000.json.gz", "data").await?;

    app.post("/backups/backup-20260101-000000.json.gz/restore")
        .acting_as(&admin)
        .form([("password", "password")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn restoring_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = create!(app::models::User::factory() { password: "password" }).await?;
    owner.assign_role("Super Admin").await?;
    storage::put("backups/backup-20260101-000000.json.gz", "data").await?;

    app.post("/backups/backup-20260101-000000.json.gz/restore")
        .from("/backups")
        .acting_as(&owner)
        .form([("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test]
async fn an_invalid_file_is_rejected_without_changing_data(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = create!(app::models::User::factory() { password: "password" }).await?;
    owner.assign_role("Super Admin").await?;
    storage::put("backups/backup-20260101-000000.json.gz", "not gzip").await?;

    app.post("/backups/backup-20260101-000000.json.gz/restore")
        .from("/backups")
        .acting_as(&owner)
        .form([("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(owner.has_role("Super Admin").await?);

    Ok(())
}

#[laravel::test]
async fn admins_can_save_the_backup_schedule(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.put("/backups/schedule")
        .acting_as(&admin)
        .form([
            ("enabled", "1"),
            ("frequency", "weekly"),
            ("hour", "3"),
            ("minute", "30"),
            ("weekday", "1"),
            ("keep", "7"),
        ])
        .await
        .assert_redirect_to("/backups");

    let schedule = app::models::BackupSchedule::current().await?;
    assert!(schedule.enabled);
    assert_eq!(
        (
            schedule.frequency.as_str(),
            schedule.hour,
            schedule.minute,
            schedule.weekday,
            schedule.keep
        ),
        ("weekly", 3, 30, 1, 7)
    );

    Ok(())
}

#[laravel::test]
async fn the_schedule_rejects_invalid_values(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.put("/backups/schedule")
        .from("/backups")
        .acting_as(&admin)
        .form([
            ("frequency", "yearly"),
            ("hour", "25"),
            ("minute", "0"),
            ("weekday", "0"),
            ("keep", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["frequency", "hour", "keep"]);

    Ok(())
}
