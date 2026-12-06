mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::{AccessSettings, GeneralSettings, LogEntry, SettingsGroup, User};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Lets the request through only when the user holds the permission, like Spatie's `permission:` middleware.
#[middleware]
pub async fn permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    name: &'static str,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    if !user.has_permission_to(name).await? {
        // ISO 27001 A.8.15 / A.8.16: denied access is evidence of misuse or a misconfigured role.
        LogEntry::activity_warning(
            Some(&user),
            "access.denied",
            format!("Denied {} (needs {name})", request.path()),
        )
        .await?;
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

/// Lets the request through only when the user has the role, like Spatie's `role:` middleware.
#[middleware]
pub async fn role(auth: Auth<User>, request: Request, next: Next, name: &'static str) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    laravel::abort_unless(user.has_role(name).await?, 403)?;

    Ok(next.run(request).await)
}

/// Ends sessions of disabled accounts and sends users who must change their password to that form.
#[middleware]
pub async fn account_guard(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    if !user.is_active {
        LogEntry::activity_warning(Some(&user), "auth.disabled_session", "Session ended: account disabled").await?;
        auth.logout().await?;
        return Ok(Redirect::to("/login").into_response());
    }

    let allowed = ["/profile/security", "/logout"];
    if user.must_change_password && !allowed.contains(&request.path()) {
        return Ok(Redirect::to("/profile/security").into_response());
    }

    Ok(next.run(request).await)
}

/// Headers beyond the framework's defaults, and no caching of signed-in pages (A.8.9, A.8.23).
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let signed_in = request.authenticated().await.unwrap_or(false);
    let secure = request.is_secure();

    let mut response = next
        .run(request)
        .await
        .with_header("referrer-policy", "strict-origin-when-cross-origin")
        .with_header(
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        )
        .with_header("cross-origin-opener-policy", "same-origin");

    // ASVS 14.4.3: a strict CSP outside local development, where Vite's dev server runs on another origin.
    if !laravel::config().app.env.is_local() {
        response = response.with_header(
            "content-security-policy",
            format!(
                "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
                 font-src 'self'; connect-src 'self' {}; object-src 'none'; base-uri 'self'; form-action 'self'; \
                 frame-ancestors 'self'",
                websocket_origin()
            ),
        );
    }

    if secure {
        response = response.with_header("strict-transport-security", "max-age=31536000; includeSubDomains");
    }

    if signed_in {
        response = response.with_header("cache-control", "no-store, private");
    }

    response
}

/// Refuses clients outside the allowlist or on the blocklist (System Settings → Access).
#[middleware]
pub async fn ip_filter(request: Request, next: Next) -> laravel::Result<Response> {
    let ip = request.ip();

    if !AccessSettings::load().await?.allows_ip(ip) {
        tracing::warn!(%ip, path = request.path(), "refused by IP access rules");
        laravel::abort!(403, "Access from your network address is not allowed.");
    }

    Ok(next.run(request).await)
}

/// Refuses writes during a freeze window, except signing in and out and lifting the freeze itself.
#[middleware]
pub async fn write_freeze(request: Request, next: Next) -> laravel::Result<Response> {
    let writes = matches!(request.method().as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
    let exempt = ["/login", "/logout"].contains(&request.path()) || request.path().starts_with("/system/access");
    if !writes || exempt {
        return Ok(next.run(request).await);
    }

    let timezone = GeneralSettings::load().await?.timezone;
    let now = laravel::now()
        .timestamp()
        .in_tz(&timezone)
        .unwrap_or_else(|_| laravel::now());
    let access = AccessSettings::load().await?;
    let Some(window) = access.active_freeze(&now) else {
        return Ok(next.run(request).await);
    };

    let message = format!("Changes are paused until {} ({}).", window.to, window.label);
    if request.header("X-Inertia").is_some() {
        laravel::inertia::flash("toast", &message)?;
        return Ok(Redirect::back().into_response());
    }

    Err(laravel::abort_with(423, message))
}

/// The Reverb server the browser opens its notification socket to.
fn websocket_origin() -> String {
    let env = |name: &str, fallback: &str| std::env::var(name).unwrap_or_else(|_| fallback.into());
    let scheme = if env("REVERB_SCHEME", "https") == "https" {
        "wss"
    } else {
        "ws"
    };
    format!(
        "{scheme}://{}:{}",
        env("REVERB_HOST", "localhost"),
        env("REVERB_PORT", "443")
    )
}
