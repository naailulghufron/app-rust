use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Notification, User};

#[laravel::query]
#[derive(Serialize)]
pub struct NotificationFilters {
    #[default]
    unread: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<NotificationFilters>,
) -> laravel::Result<Page> {
    let notifications = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .filter(filters.unread.then(|| Notification::read_at.is_null()))
        .order_by(Notification::id.desc())
        .paginate(25)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Notifications/Index",
        props! { notifications, filters },
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    notification: Notification,
) -> laravel::Result<Redirect> {
    // 404 rather than 403, so nobody can probe other people's notification IDs.
    laravel::abort_unless(notification.user_id == user.id, 404)?;

    notification.delete().await?;

    Ok(Redirect::back())
}
