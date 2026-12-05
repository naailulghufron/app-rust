use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    analytics, backup_restores, backup_schedules, backup_uploads, backups, dashboard, log_sources, log_verifications,
    logs, roles, session, settings, user_options, users,
};
use crate::http::middleware::{account_guard, permission};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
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

        route.get("/roles", roles::index).middleware(permission("roles.view"));
        route
            .get("/roles/create", roles::create)
            .middleware(permission("roles.create"));
        route
            .post("/roles", roles::store)
            .middleware(permission("roles.create"));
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

        route.get("/settings", async || Redirect::to("/settings/profile"));
        route.get("/settings/profile", settings::profile::edit);
        route.put("/settings/profile", settings::profile::update);
        route.get("/settings/password", settings::password::edit);
        route.put("/settings/password", settings::password::update);
        route.post("/logout", session::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
