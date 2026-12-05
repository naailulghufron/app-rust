use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

pub async fn show(_: Authenticated<User>) -> laravel::Result<Page> {
    let since = laravel::now().minus(30.days()).timestamp();

    let recent = User::query().filter(User::created_at.ge(since)).get().await?;
    let signups: Vec<Timestamp> = recent.iter().map(|user| user.created_at).collect();
    let verified_signups = recent.iter().filter(|user| user.email_verified_at.is_some()).count();

    Ok(inertia::render(
        "Analytics",
        props! {
            totalUsers => User::query().count().await?,
            signups => signups,
            verifiedSignups => verified_signups,
        },
    ))
}
