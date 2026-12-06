use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{Comment, LogEntry, User};
use crate::records;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreComment {
    #[validate(required, max_length(5000))]
    body: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params((kind, uuid)): Params<(String, Uuid)>,
) -> laravel::Result<Json<Value>> {
    let (record, id) = records::resolve(&user, &kind, uuid, false).await?;

    let comments = Comment::query()
        .filter(Comment::record_type.eq(record.key()) & Comment::record_id.eq(id as i64))
        .order_by(Comment::id)
        .get()
        .await?;

    let mut rows = Vec::with_capacity(comments.len());
    for comment in comments {
        let author = match comment.user_id {
            Some(author) => User::find(author).await?.map(|author| author.name),
            None => None,
        };
        let mine = comment.user_id == Some(user.id);
        let mut row = serde_json::to_value(&comment)?;
        row["author"] = json!(author);
        row["mine"] = json!(mine);
        rows.push(row);
    }

    Ok(Json(json!({ "data": rows })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((kind, uuid)): Params<(String, Uuid)>,
    Valid(form): Valid<StoreComment>,
) -> laravel::Result<Json<Value>> {
    // Anyone who can view the record may discuss it.
    let (record, id) = records::resolve(&user, &kind, uuid, false).await?;

    let comment = create!(Comment {
        record_type: record.key(),
        record_id: id as i64,
        user_id: Some(user.id),
        body: form.body.trim(),
    })
    .await?;

    LogEntry::activity_with(
        Some(&user),
        "comment.added",
        "Added a comment",
        json!({ record.context_key(): id, "comment_id": comment.id }),
    )
    .await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, comment: Comment) -> laravel::Result<Json<Value>> {
    let own = comment.user_id == Some(user.id);
    // Authors delete their own comments; editors of the record may remove anyone's.
    records::authorize(&user, &comment.record_type, comment.record_id as u64, !own).await?;

    comment.delete().await?;

    Ok(Json(json!({ "deleted": true })))
}
