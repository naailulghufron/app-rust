use app::models::{LogEntry, User};
use app::testing::user_with_role;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_options_are_searchable_and_paginated(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    User::factory().count(25).create().await?;
    create!(User::factory() { name: "Zelda Unique" }).await?;

    app.get("/options/users")
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count_at("data", 20)
        .assert_json_path("hasMore", true);

    app.get("/options/users?search=zelda")
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.label", "Zelda Unique")
        .assert_json_path("hasMore", false);

    Ok(())
}

#[laravel::test]
async fn user_options_resolve_selected_ids(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let picked = create!(User::factory() { name: "Picked Person" }).await?;

    app.get(format!("/options/users?ids[]={}", picked.id))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.label", "Picked Person");

    Ok(())
}

#[laravel::test]
async fn user_options_require_permission(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;

    app.get("/options/users").acting_as(&viewer).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn logs_can_be_filtered_by_user(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    let other = user_with_role("Viewer").await?;
    LogEntry::activity(Some(&admin), "a", "admin did a thing").await?;
    LogEntry::activity(Some(&other), "b", "viewer did a thing").await?;

    app.get(format!("/logs?user={}", other.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("viewer did a thing")
        .assert_dont_see("admin did a thing");

    Ok(())
}
