//! Records that support attachments, comments and history, and who may see or change them.

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{Role, User};

#[derive(Clone, Copy, PartialEq)]
pub enum RecordType {
    User,
    Role,
}

impl RecordType {
    /// The URL segment, e.g. `/records/users/5/attachments`.
    pub fn parse(segment: &str) -> Option<Self> {
        match segment {
            "users" => Some(RecordType::User),
            "roles" => Some(RecordType::Role),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            RecordType::User => "users",
            RecordType::Role => "roles",
        }
    }

    /// The key activity-log entries use to point at a record of this type.
    pub fn context_key(self) -> &'static str {
        match self {
            RecordType::User => "user_id",
            RecordType::Role => "role_id",
        }
    }

    fn permissions(self) -> (&'static str, &'static str) {
        match self {
            RecordType::User => ("users.view", "users.edit"),
            RecordType::Role => ("roles.view", "roles.edit"),
        }
    }

    /// The internal ID of the record a URL's public UUID names.
    async fn find(self, uuid: Uuid) -> laravel::Result<Option<u64>> {
        Ok(match self {
            RecordType::User => User::first_where(User::uuid.eq(uuid)).await?.map(|user| user.id),
            RecordType::Role => Role::first_where(Role::uuid.eq(uuid)).await?.map(|role| role.id),
        })
    }

    async fn exists(self, id: u64) -> laravel::Result<bool> {
        Ok(match self {
            RecordType::User => User::find(id).await?.is_some(),
            RecordType::Role => Role::find(id).await?.is_some(),
        })
    }
}

/// Resolves `{type}/{id}` and checks the user may view it, or change it when `write` is set.
/// Unknown types, missing records and denied access all answer 404, so nothing is revealed.
pub async fn authorize(user: &User, segment: &str, id: u64, write: bool) -> laravel::Result<RecordType> {
    let record = RecordType::parse(segment).or_abort(404)?;
    let (view, edit) = record.permissions();

    let allowed = user.has_permission_to(if write { edit } else { view }).await?;
    laravel::abort_unless(allowed && record.exists(id).await?, 404)?;

    Ok(record)
}

/// Like [`authorize`], for a `{type}/{uuid}` URL; returns the record's internal ID too.
pub async fn resolve(user: &User, segment: &str, uuid: Uuid, write: bool) -> laravel::Result<(RecordType, u64)> {
    let record = RecordType::parse(segment).or_abort(404)?;
    let id = record.find(uuid).await?.or_abort(404)?;

    Ok((authorize(user, segment, id, write).await?, id))
}
