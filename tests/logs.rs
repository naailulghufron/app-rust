use app::models::{LogEntry, LogSource};
use app::testing::user_with_role;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_collector_rejects_a_missing_or_invalid_key(app: Application) {
    let body = json!({ "logs": [{ "level": "info", "message": "hi" }] });

    app.post("/api/logs").json(body.clone()).await.assert_status(401);
    app.post("/api/logs")
        .header("authorization", "Bearer nope")
        .json(body)
        .await
        .assert_status(401);
}

#[laravel::test]
async fn the_collector_stores_a_batch_of_logs(app: Application) -> laravel::Result<()> {
    let (source, key) = LogSource::register("erp", None).await?;

    app.post("/api/logs")
        .header("authorization", format!("Bearer {key}"))
        .json(json!({ "logs": [
            { "level": "ERROR", "message": "Payment failed", "channel": "billing", "context": { "order": 42 } },
            { "level": "info", "message": "Started" },
        ]}))
        .await
        .assert_status(202)
        .assert_json(json!({ "accepted": 2 }));

    let entries = LogEntry::query()
        .filter(LogEntry::log_source_id.eq(source.id))
        .get()
        .await?;
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .any(|entry| entry.level == "error" && entry.channel == "billing")
    );

    let source = LogSource::find(source.id).await?.unwrap();
    assert!(source.last_seen_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_collector_validates_entries(app: Application) -> laravel::Result<()> {
    let (_, key) = LogSource::register("erp", None).await?;

    app.post("/api/logs")
        .header("authorization", format!("Bearer {key}"))
        .json(json!({ "logs": [{ "level": "loud", "message": "" }] }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn logging_in_is_recorded_in_the_activity_log(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Viewer").await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let logged = LogEntry::query()
        .filter(LogEntry::user_id.eq(user.id) & LogEntry::event.eq("auth.login"))
        .exists()
        .await?;
    assert!(logged);

    Ok(())
}

#[laravel::test]
async fn the_logs_page_requires_permission(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("Viewer").await?;
    let admin = user_with_role("Admin").await?;
    LogEntry::activity(Some(&admin), "test.event", "Something happened").await?;

    app.get("/logs").acting_as(&viewer).await.assert_forbidden();
    app.get("/logs")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Something happened");

    Ok(())
}

#[laravel::test]
async fn logs_can_be_filtered_by_level(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;
    LogEntry::activity(Some(&admin), "a", "an info line").await?;
    LogEntry::activity_warning(Some(&admin), "b", "a warning line").await?;

    app.get("/logs?level=warning")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("a warning line")
        .assert_dont_see("an info line");

    Ok(())
}

#[laravel::test]
async fn admins_can_register_and_delete_a_source(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Admin").await?;

    app.post("/logs/sources")
        .acting_as(&admin)
        .form([("name", "warehouse")])
        .await
        .assert_redirect_to("/logs/sources");

    let source = LogSource::first_where(LogSource::name.eq("warehouse")).await?.unwrap();
    create!(LogEntry {
        log_source_id: Some(source.id),
        user_id: None::<u64>,
        level: "info",
        channel: "app",
        event: None::<String>,
        message: "hello",
        context: None::<serde_json::Value>,
        ip_address: None::<String>,
        logged_at: laravel::now().timestamp(),
    })
    .await?;

    app.delete(format!("/logs/sources/{}", source.uuid))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/logs/sources");

    assert!(LogSource::find(source.id).await?.is_none());
    assert!(
        !LogEntry::query()
            .filter(LogEntry::log_source_id.eq(source.id))
            .exists()
            .await?
    );

    Ok(())
}
