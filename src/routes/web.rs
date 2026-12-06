use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    account, analytics, attachments, backup_restores, backup_schedules, backup_uploads, backups, comments, dashboard,
    favorites, log_sources, log_verifications, logs, microsoft_login, notification_reads, notifications,
    record_history, role_members, roles, session, system, user_avatars, user_options, users,
};
use crate::http::middleware::{account_guard, permission};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/auth/microsoft/redirect", microsoft_login::redirect);
        route.get("/auth/microsoft/callback", microsoft_login::callback);
    });

    route.middleware(Authenticate).middleware(account_guard).group(|route| {
        route
            .get("/dashboard", dashboard::show)
            .middleware(permission("dashboard.view"));
        route
            .get("/analytics", analytics::show)
            .middleware(permission("analytics.view"));

        route
            .get("/options/users", user_options::index)
            .middleware(permission("users.view"));
        route.get("/users", users::index).middleware(permission("users.view"));
        route
            .get("/users/create", users::create)
            .middleware(permission("users.create"));
        route
            .post("/users", users::store)
            .middleware(permission("users.create"));
        route
            .get("/users/{user}/edit", users::edit)
            .middleware(permission("users.edit"));
        route
            .put("/users/{user}", users::update)
            .middleware(permission("users.edit"));
        route
            .delete("/users/{user}", users::destroy)
            .middleware(permission("users.delete"));
        route.get("/users/{user}/avatar", user_avatars::show);
        route
            .post("/users/{user}/avatar", user_avatars::store)
            .middleware(permission("users.edit"));
        route
            .delete("/users/{user}/avatar", user_avatars::destroy)
            .middleware(permission("users.edit"));

        route.get("/roles", roles::index).middleware(permission("roles.view"));
        route
            .get("/roles/create", roles::create)
            .middleware(permission("roles.create"));
        route
            .post("/roles", roles::store)
            .middleware(permission("roles.create"));
        route
            .get("/roles/{role}", roles::show)
            .middleware(permission("roles.view"));
        route
            .post("/roles/{role}/members", role_members::store)
            .middleware(permission("roles.edit"));
        route
            .delete("/roles/{role}/members/{user}", role_members::destroy)
            .middleware(permission("roles.edit"));
        route
            .get("/roles/{role}/edit", roles::edit)
            .middleware(permission("roles.edit"));
        route
            .put("/roles/{role}", roles::update)
            .middleware(permission("roles.edit"));
        route
            .delete("/roles/{role}", roles::destroy)
            .middleware(permission("roles.delete"));

        route.get("/logs", logs::index).middleware(permission("logs.view"));
        route
            .post("/logs/verification", log_verifications::store)
            .middleware(permission("logs.view"));
        route
            .get("/logs/sources", log_sources::index)
            .middleware(permission("logs.manage"));
        route
            .post("/logs/sources", log_sources::store)
            .middleware(permission("logs.manage"));
        route
            .delete("/logs/sources/{log_source}", log_sources::destroy)
            .middleware(permission("logs.manage"));

        route
            .get("/backups", backups::index)
            .middleware(permission("backups.manage"));
        route
            .post("/backups", backups::store)
            .middleware(permission("backups.manage"));
        route
            .put("/backups/schedule", backup_schedules::update)
            .middleware(permission("backups.manage"));
        route
            .post("/backups/uploads", backup_uploads::store)
            .middleware(permission("backups.manage"));
        route
            .get("/backups/{backup}", backups::show)
            .middleware(permission("backups.manage"));
        route
            .delete("/backups/{backup}", backups::destroy)
            .middleware(permission("backups.manage"));
        route
            .post("/backups/{backup}/restore", backup_restores::store)
            .middleware(permission("backups.restore"));

        route.get("/system", async || Redirect::to("/system/general"));
        route
            .get("/system/general", system::general::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/general", system::general::update)
            .middleware(permission("settings.manage"));
        route
            .get("/system/security", system::security::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/security", system::security::update)
            .middleware(permission("settings.manage"));
        route
            .get("/system/microsoft", system::microsoft::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/microsoft", system::microsoft::update)
            .middleware(permission("settings.manage"));
        route
            .get("/system/ldap", system::ldap::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/ldap", system::ldap::update)
            .middleware(permission("settings.manage"));
        route
            .post("/system/ldap/test", system::directory_tests::store)
            .middleware(permission("settings.manage"));
        route
            .get("/system/access", system::access::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/access", system::access::update)
            .middleware(permission("settings.manage"));
        route
            .get("/system/status", system::status::show)
            .middleware(permission("settings.manage"));

        route.get("/records/{kind}/{id}/attachments", attachments::index);
        route.post("/records/{kind}/{id}/attachments", attachments::store);
        route.get("/attachments/{attachment}", attachments::show);
        route.delete("/attachments/{attachment}", attachments::destroy);
        route.get("/records/{kind}/{id}/comments", comments::index);
        route.post("/records/{kind}/{id}/comments", comments::store);
        route.delete("/comments/{comment}", comments::destroy);
        route.get("/records/{kind}/{id}/history", record_history::index);
        route.post("/favorites", favorites::store);
        route.delete("/favorites/{favorite}", favorites::destroy);
        route.get("/notifications", notifications::index);
        route.post("/notifications/read", notification_reads::store);
        route.delete("/notifications/{notification}", notifications::destroy);
        route.get("/profile/notifications", account::notifications::edit);
        route.put("/profile/notifications", account::notifications::update);
        route
            .get("/system/mail", system::mail::edit)
            .middleware(permission("settings.manage"));
        route
            .put("/system/mail", system::mail::update)
            .middleware(permission("settings.manage"));
        route
            .post("/system/mail/test", system::mail_tests::store)
            .middleware(permission("settings.manage"));
        route.post("/profile/avatar", account::avatar::store);
        route.delete("/profile/avatar", account::avatar::destroy);
        route.get("/profile", account::profile::edit);
        route.put("/profile", account::profile::update);
        route.get("/profile/security", account::password::edit);
        route.put("/profile/security", account::password::update);
        route.post("/logout", session::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
