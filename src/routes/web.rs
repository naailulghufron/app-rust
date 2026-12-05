use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    analytics, dashboard, log_sources, logs, roles, session, settings, user_roles, users, welcome,
};
use crate::http::middleware::permission;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route
            .get("/dashboard", dashboard::show)
            .middleware(permission("dashboard.view"));
        route
            .get("/analytics", analytics::show)
            .middleware(permission("analytics.view"));

        route.get("/users", users::index).middleware(permission("users.view"));
        route
            .get("/users/{user}/roles", user_roles::edit)
            .middleware(permission("users.edit"));
        route
            .put("/users/{user}/roles", user_roles::update)
            .middleware(permission("users.edit"));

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
            .get("/logs/sources", log_sources::index)
            .middleware(permission("logs.manage"));
        route
            .post("/logs/sources", log_sources::store)
            .middleware(permission("logs.manage"));
        route
            .delete("/logs/sources/{log_source}", log_sources::destroy)
            .middleware(permission("logs.manage"));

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
