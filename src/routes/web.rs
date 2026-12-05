use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{analytics, dashboard, session, settings, users, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/users", users::index);
        route.get("/analytics", analytics::show);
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
