use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Notification, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MarkRead {
    /// One notification, or every unread one when absent.
    id: Option<u64>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<MarkRead>,
) -> laravel::Result<Redirect> {
    match form.id {
        Some(id) => {
            let mut notification = Notification::find(id)
                .await?
                .filter(|notification| notification.user_id == user.id)
                .or_abort(404)?;
            if notification.read_at.is_none() {
                update!(notification {
                    read_at: Some(laravel::now().timestamp())
                })
                .await?;
            }
        }
        None => Notification::mark_all_read(user.id).await?,
    }

    Ok(Redirect::back())
}
