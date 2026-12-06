use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{Attachment, LogEntry, User};
use crate::records;

/// Office documents, PDFs, images and archives; no HTML, SVG or scripts that a browser could run.
const ALLOWED: [&str; 14] = [
    "pdf", "png", "jpg", "jpeg", "gif", "webp", "doc", "docx", "xls", "xlsx", "csv", "txt", "zip", "ppt",
];

#[laravel::input]
#[validate(authenticated)]
pub struct UploadAttachment {
    #[validate(required, max_kilobytes(10240))]
    file: UploadedFile,
    #[validate(max_length(150))]
    name: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params((kind, uuid)): Params<(String, Uuid)>,
) -> laravel::Result<Json<Value>> {
    let (record, id) = records::resolve(&user, &kind, uuid, false).await?;

    let attachments = Attachment::query()
        .filter(Attachment::record_type.eq(record.key()) & Attachment::record_id.eq(id as i64))
        .order_by(Attachment::id.desc())
        .get()
        .await?;

    Ok(Json(json!({ "data": with_uploader(attachments).await? })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((kind, uuid)): Params<(String, Uuid)>,
    Valid(form): Valid<UploadAttachment>,
) -> laravel::Result<Json<Value>> {
    let (record, id) = records::resolve(&user, &kind, uuid, true).await?;

    let original = form.file.client_name().to_string();
    let extension = original
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_lowercase())
        .unwrap_or_default();
    if !ALLOWED.contains(&extension.as_str()) {
        laravel::validation::invalid!(file => format!("Allowed file types: {}.", ALLOWED.join(", ")));
    }

    // Stored under a random name, so a crafted file name can never pick or overwrite a path.
    let directory = format!("attachments/{}/{id}", record.key());
    let path = form
        .file
        .store_as(&directory, format!("{}.{extension}", laravel::str::random(32)))
        .await?;
    let name = form
        .name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| original.clone());

    let attachment = create!(Attachment {
        record_type: record.key(),
        record_id: id as i64,
        name: name.trim(),
        file_name: &original,
        path: &path,
        mime_type: Some(format!("application/{extension}")),
        size: form.file.size() as i64,
        uploaded_by: Some(user.id),
    })
    .await?;

    LogEntry::activity_with(
        Some(&user),
        "attachment.uploaded",
        format!("Attached {original}"),
        json!({ record.context_key(): id, "attachment_id": attachment.id }),
    )
    .await?;

    Ok(Json(json!({ "data": attachment })))
}

pub async fn show(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<FileResponse> {
    records::authorize(&user, &attachment.record_type, attachment.record_id as u64, false).await?;

    // Always a download, never shown inline, so an uploaded file can't run in this site's origin.
    Ok(storage::download(&attachment.path)?.name(&attachment.file_name))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<Json<Value>> {
    let record = records::authorize(&user, &attachment.record_type, attachment.record_id as u64, true).await?;

    storage::delete(&attachment.path).await?;
    let (id, name) = (attachment.record_id, attachment.file_name.clone());
    attachment.delete().await?;

    LogEntry::activity_with(
        Some(&user),
        "attachment.deleted",
        format!("Removed attachment {name}"),
        json!({ record.context_key(): id }),
    )
    .await?;

    Ok(Json(json!({ "deleted": true })))
}

async fn with_uploader(attachments: Vec<Attachment>) -> laravel::Result<Vec<Value>> {
    let mut rows = Vec::with_capacity(attachments.len());
    for attachment in attachments {
        let uploader = match attachment.uploaded_by {
            Some(id) => User::find(id).await?.map(|user| user.name),
            None => None,
        };
        let mut row = serde_json::to_value(&attachment)?;
        row["uploader"] = json!(uploader);
        rows.push(row);
    }

    Ok(rows)
}
