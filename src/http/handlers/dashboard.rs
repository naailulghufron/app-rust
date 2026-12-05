use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(_: Authenticated<User>) -> laravel::Result<Page> {
    let now = laravel::now();
    let week_ago = now.minus(7.days()).timestamp();
    let two_weeks_ago = now.minus(14.days()).timestamp();

    let total_users = User::query().count().await?;
    let verified_users = User::query()
        .filter(User::email_verified_at.is_not_null())
        .count()
        .await?;

    let recent_signups = User::query()
        .filter(User::created_at.ge(two_weeks_ago))
        .get()
        .await?;
    let signups: Vec<Timestamp> = recent_signups.iter().map(|user| user.created_at).collect();
    let new_this_week = signups.iter().filter(|at| **at >= week_ago).count();

    let recent_users = User::query()
        .order_by(User::created_at.desc())
        .limit(6)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            totalUsers => total_users,
            verifiedUsers => verified_users,
            newThisWeek => new_this_week,
            newLastWeek => signups.len() - new_this_week,
            signups => signups,
            recentUsers => recent_users,
        },
    ))
}
