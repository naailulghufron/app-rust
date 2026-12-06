use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("users.{id}", user);
}

/// Each user listens for their own notifications only.
async fn user(Params(id): Params<u64>, user: Authenticated<User>) -> bool {
    user.id == id
}
