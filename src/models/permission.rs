use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Role, User};

#[model]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Permission {
    /// The module a permission belongs to, e.g. `users` for `users.edit`.
    pub fn group(&self) -> &str {
        self.name.split_once('.').map_or(&self.name, |(group, _)| group)
    }
}
