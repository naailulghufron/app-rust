use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Favorite, User};

const LIMIT: u64 = 30;

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleFavorite {
    #[validate(required, max_length(255))]
    url: String,
    #[validate(required, max_length(150))]
    title: String,
}

/// Stars the page, or unstars it when it is already a favorite.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ToggleFavorite>,
) -> laravel::Result<Redirect> {
    // Only paths inside this app, so a favorite can never point somewhere else.
    if !form.url.starts_with('/') || form.url.starts_with("//") {
        invalid!(url => "Only pages in this application can be favorites.");
    }

    match Favorite::first_where(Favorite::user_id.eq(user.id) & Favorite::url.eq(&form.url)).await? {
        Some(favorite) => {
            favorite.delete().await?;
            inertia::flash("toast", "Removed from favorites.")?;
        }
        None => {
            if Favorite::query().filter(Favorite::user_id.eq(user.id)).count().await? >= LIMIT {
                invalid!(url => format!("You can keep up to {LIMIT} favorites. Remove one first."));
            }
            create!(Favorite {
                user_id: user.id,
                url: &form.url,
                title: form.title.trim()
            })
            .await?;
            inertia::flash("toast", "Added to favorites.")?;
        }
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, favorite: Favorite) -> laravel::Result<Redirect> {
    laravel::abort_unless(favorite.user_id == user.id, 404)?;
    favorite.delete().await?;

    Ok(Redirect::back())
}
