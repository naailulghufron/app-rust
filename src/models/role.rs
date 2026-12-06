use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Permission, User};

/// A role that bypasses every permission check, like Spatie's `Gate::before` super-admin pattern.
pub const SUPER_ADMIN: &str = "Super Admin";

#[model(route_key = "uuid")]
pub struct Role {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Role {
    pub fn is_super_admin(&self) -> bool {
        self.name == SUPER_ADMIN
    }
}
