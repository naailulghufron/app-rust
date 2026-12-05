use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    User::factory()
        .count(40)
        .sequence(|user, _, index| {
            let joined = laravel::now().minus(((index * 7 % 30) as i64).days());
            user.created_at(joined.timestamp())
                .email_verified_at((index % 4 != 0).then(laravel::now))
        })
        .create()
        .await?;

    Ok(())
}
