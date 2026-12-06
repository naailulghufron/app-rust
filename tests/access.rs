use app::models::{AccessSettings, FreezeWindow, SettingsGroup, User};
use app::testing::user_with_role;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn weekday_window(from: &str, to: &str) -> FreezeWindow {
    FreezeWindow {
        label: "Closing".into(),
        days: vec![1, 2, 3, 4, 5],
        from: from.into(),
        to: to.into(),
        ..Default::default()
    }
}

/// Monday 2026-12-07, 10:00 in Asia/Jakarta (the default time zone).
fn monday_morning() -> Timestamp {
    "2026-12-07T03:00:00Z".parse().unwrap()
}

#[laravel::test]
async fn access_and_status_pages_require_permission(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Manager").await?;
    let admin = user_with_role("Super Admin").await?;

    for page in ["/system/access", "/system/status"] {
        app.get(page).acting_as(&manager).await.assert_forbidden();
        app.get(page).acting_as(&admin).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn blocked_addresses_are_refused(app: Application) -> laravel::Result<()> {
    AccessSettings {
        ip_blocklist: vec!["0.0.0.0/0".into(), "::/0".into()],
        ..Default::default()
    }
    .save()
    .await?;

    app.get("/login").await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn rules_that_would_lock_out_the_admin_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/access")
        .from("/system/access")
        .acting_as(&admin)
        .json(json!({ "ip_allowlist": ["203.0.113.0/24"], "ip_blocklist": [], "freeze_windows": [] }))
        .await
        .assert_unprocessable();

    app.put("/system/access")
        .from("/system/access")
        .acting_as(&admin)
        .json(json!({ "ip_allowlist": [], "ip_blocklist": ["not-an-ip"], "freeze_windows": [] }))
        .await
        .assert_unprocessable();

    assert!(AccessSettings::load().await?.ip_allowlist.is_empty());

    Ok(())
}

#[laravel::test]
async fn admins_can_save_access_rules(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;

    app.put("/system/access")
        .from("/system/access")
        .acting_as(&admin)
        .json(json!({
            "ip_allowlist": [],
            "ip_blocklist": [" 198.51.100.7 ", "198.51.100.7", "2001:db8::/32"],
            "freeze_windows": [{ "label": "Closing", "days": [1, 5], "from": "22:00", "to": "02:00" }],
        }))
        .await
        .assert_redirect_to("/system/access");

    let settings = AccessSettings::load().await?;
    assert_eq!(settings.ip_blocklist, ["198.51.100.7", "2001:db8::/32"]);
    assert_eq!(settings.freeze_windows[0].days, [1, 5]);

    Ok(())
}

#[laravel::test]
async fn writes_are_refused_during_a_freeze(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;
    AccessSettings {
        freeze_windows: vec![weekday_window("09:00", "17:00")],
        ..Default::default()
    }
    .save()
    .await?;
    app.travel_to(monday_morning());

    app.get("/users").acting_as(&admin).await.assert_ok();
    app.delete(format!("/users/{}", admin.uuid))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_status(423);
    app.delete(format!("/users/{}", admin.uuid))
        .from("/users")
        .acting_as(&admin)
        .header("x-inertia", "true")
        .await
        .assert_redirect_to("/users");
    assert!(User::find(admin.id).await?.is_some());

    app.put("/system/access")
        .from("/system/access")
        .acting_as(&admin)
        .json(json!({ "ip_allowlist": [], "ip_blocklist": [], "freeze_windows": [] }))
        .await
        .assert_redirect_to("/system/access");

    Ok(())
}

#[laravel::test]
async fn writes_are_allowed_outside_a_freeze(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("Super Admin").await?;
    AccessSettings {
        freeze_windows: vec![weekday_window("12:00", "13:00")],
        ..Default::default()
    }
    .save()
    .await?;
    app.travel_to(monday_morning());

    let manager = user_with_role("Manager").await?;
    app.delete(format!("/users/{}", manager.uuid))
        .from("/users")
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(User::find(manager.id).await?.is_none());

    Ok(())
}

#[test]
fn overnight_windows_cover_the_morning_after() {
    let access = AccessSettings {
        freeze_windows: vec![FreezeWindow {
            days: vec![5],
            ..weekday_window("22:00", "02:00")
        }],
        ..Default::default()
    };
    let at = |time: &str| time.parse::<Timestamp>().unwrap().in_tz("Asia/Jakarta").unwrap();

    // Friday 23:00, Saturday 01:00 and Saturday 03:00 local time.
    assert!(access.active_freeze(&at("2026-12-11T16:00:00Z")).is_some());
    assert!(access.active_freeze(&at("2026-12-11T18:00:00Z")).is_some());
    assert!(access.active_freeze(&at("2026-12-11T20:00:00Z")).is_none());
}

#[test]
fn allowlists_and_blocklists_match_cidr_ranges() {
    let access = AccessSettings {
        ip_allowlist: vec!["10.0.0.0/8".into()],
        ip_blocklist: vec!["10.9.9.9".into()],
        ..Default::default()
    };

    assert!(access.allows_ip("10.1.2.3".parse().unwrap()));
    assert!(access.allows_ip("::ffff:10.1.2.3".parse().unwrap()));
    assert!(!access.allows_ip("10.9.9.9".parse().unwrap()));
    assert!(!access.allows_ip("192.168.1.1".parse().unwrap()));
}
