use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::User;

/// The shape every lazy-loaded `<SelectBox url="..">` expects.
#[derive(Serialize)]
pub struct SelectOption {
    value: u64,
    label: String,
    hint: String,
}

#[laravel::query]
pub struct OptionQuery {
    #[default]
    #[validate(max_length(100))]
    search: String,
    /// Looks up specific options, used to show labels for values that are already selected.
    #[default]
    #[validate(max_items(100))]
    ids: Vec<u64>,
}

pub async fn index(Query(query): Query<OptionQuery>) -> laravel::Result<Json<Value>> {
    let mut users = User::query().order_by(User::name).order_by(User::id);

    if !query.ids.is_empty() {
        users = users.filter(User::id.is_in(query.ids));
    } else if !query.search.is_empty() {
        let term = format!("%{}%", query.search);
        users = users.filter(User::name.like(&term) | User::email.like(&term));
    }

    let page = users.simple_paginate(20).await?.map(|user| SelectOption {
        value: user.id,
        label: user.name,
        hint: user.email,
    });

    Ok(Json(json!({ "data": page.items(), "hasMore": page.has_more_pages() })))
}
