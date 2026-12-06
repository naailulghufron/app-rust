use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Permission, Role, SUPER_ADMIN};

#[model(route_key = "uuid")]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[default]
    pub is_active: bool,
    #[default]
    pub must_change_password: bool,
    #[default]
    #[serde(skip)]
    pub failed_login_attempts: i32,
    pub locked_until: Option<Timestamp>,
    pub last_login_at: Option<Timestamp>,
    pub last_login_ip: Option<String>,
    pub password_changed_at: Option<Timestamp>,
    /// `local`, `ldap` or `microsoft`: where the user's password is checked.
    #[default]
    pub auth_source: String,
    #[serde(skip)]
    pub external_id: Option<String>,
    /// Kinds of notification the user turned email off for, e.g. `{"backup.failed": false}`.
    #[serde(skip)]
    pub notification_preferences: Option<serde_json::Value>,
    /// File name of the profile photo under `avatars/`, random so the URL changes with each upload.
    pub avatar: Option<String>,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
}

impl User {
    pub fn wants_email(&self, kind: &str) -> bool {
        let default = crate::models::KINDS
            .iter()
            .find(|known| known.key == kind)
            .is_some_and(|known| known.email);

        self.notification_preferences
            .as_ref()
            .and_then(|preferences| preferences.get(kind))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(default)
    }

    pub fn is_locked(&self) -> bool {
        self.locked_until
            .is_some_and(|until| until > laravel::now().timestamp())
    }

    pub async fn has_role(&self, name: &str) -> laravel::Result<bool> {
        self.roles().query().filter(Role::name.eq(name)).exists().await
    }

    pub async fn is_super_admin(&self) -> laravel::Result<bool> {
        self.has_role(SUPER_ADMIN).await
    }

    /// Checks a permission granted directly or through any of the user's roles.
    pub async fn has_permission_to(&self, name: &str) -> laravel::Result<bool> {
        if self.is_super_admin().await? {
            return Ok(true);
        }

        Permission::query()
            .filter(Permission::name.eq(name) & self.grants())
            .exists()
            .await
    }

    /// Every permission name the user holds, directly or through roles.
    pub async fn permission_names(&self) -> laravel::Result<Vec<String>> {
        let permissions = if self.is_super_admin().await? {
            Permission::query().get().await?
        } else {
            Permission::query().filter(self.grants()).get().await?
        };

        Ok(permissions.into_iter().map(|permission| permission.name).collect())
    }

    pub async fn role_names(&self) -> laravel::Result<Vec<String>> {
        let roles = self.roles().query().order_by(Role::name).get().await?;

        Ok(roles.into_iter().map(|role| role.name).collect())
    }

    pub async fn assign_role(&self, name: &str) -> laravel::Result<()> {
        if self.has_role(name).await? {
            return Ok(());
        }

        let role = Role::query().filter(Role::name.eq(name)).first_or_fail().await?;
        self.roles().attach(&role).await?;

        Ok(())
    }

    fn grants(&self) -> laravel::db::Condition {
        Permission::users.exists_where(User::id.eq(self.id))
            | Permission::roles.exists_where(Role::users.exists_where(User::id.eq(self.id)))
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
