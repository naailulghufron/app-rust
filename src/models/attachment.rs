use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A file attached to any record (`record_type` + `record_id`), shown in the record drawer.
#[model(route_key = "uuid")]
pub struct Attachment {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub record_type: String,
    pub record_id: i64,
    pub name: String,
    pub file_name: String,
    #[serde(skip)]
    pub path: String,
    pub mime_type: Option<String>,
    pub size: i64,
    pub uploaded_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A note left on any record.
#[model(route_key = "uuid")]
pub struct Comment {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub record_type: String,
    pub record_id: i64,
    pub user_id: Option<u64>,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A page a user starred, shown in their sidebar and command palette.
#[model(route_key = "uuid")]
pub struct Favorite {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub user_id: u64,
    pub url: String,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
