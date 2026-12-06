use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::{broadcast, db};
use serde::Serialize;

use crate::jobs::SendEmail;
use crate::models::{MailSettings, SettingsGroup, User};

/// The kinds of notification users can receive, with whether email is on by default.
pub const KINDS: &[Kind] = &[
    Kind {
        key: "account.locked",
        label: "Account locked after failed sign-ins",
        group: "Security",
        email: true,
    },
    Kind {
        key: "account.password_changed",
        label: "Your password was changed",
        group: "Security",
        email: true,
    },
    Kind {
        key: "account.roles_changed",
        label: "Your roles or access changed",
        group: "Security",
        email: true,
    },
    Kind {
        key: "backup.failed",
        label: "A scheduled backup failed",
        group: "Administration",
        email: true,
    },
    Kind {
        key: "logs.tampered",
        label: "The audit log failed its integrity check",
        group: "Administration",
        email: true,
    },
    Kind {
        key: "sso.secret_expiring",
        label: "The Microsoft 365 client secret expires soon",
        group: "Administration",
        email: true,
    },
];

#[derive(Clone, Copy, Serialize)]
pub struct Kind {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub email: bool,
}

/// An in-app notification for one user.
#[model(route_key = "uuid")]
pub struct Notification {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub user_id: u64,
    pub kind: String,
    #[default]
    pub level: String,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// What to tell users. `notify` stores it in-app and emails those who want it.
pub struct Notice {
    pub kind: &'static str,
    /// `info`, `success`, `warning` or `danger`.
    pub level: &'static str,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
}

impl Notice {
    pub fn new(kind: &'static str, level: &'static str, title: impl Into<String>, body: impl Into<String>) -> Self {
        Notice {
            kind,
            level,
            title: title.into(),
            body: body.into(),
            url: None,
        }
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }
}

/// Notifies each user in-app and, when SMTP is on and they haven't opted out, by email.
pub async fn notify(users: &[User], notice: Notice) -> laravel::Result<()> {
    let mail = MailSettings::load().await?;

    for user in users {
        let notification = create!(Notification {
            user_id: user.id,
            kind: notice.kind,
            level: notice.level,
            title: &notice.title,
            body: &notice.body,
            url: notice.url.as_deref(),
        })
        .await?;

        broadcast::private(format!("users.{}", user.id))
            .send("notification.created", serde_json::to_value(&notification)?)
            .await?;

        if mail.enabled && user.is_active && user.wants_email(notice.kind) {
            SendEmail {
                to: user.email.clone(),
                name: user.name.clone(),
                subject: notice.title.clone(),
                body: notice.body.clone(),
                url: notice.url.clone(),
            }
            .dispatch()
            .await?;
        }
    }

    Ok(())
}

/// Active users holding a permission (directly, through a role, or as Super Admin).
pub async fn users_with_permission(permission: &str) -> laravel::Result<Vec<User>> {
    let mut found = Vec::new();
    for user in User::query().filter(User::is_active.eq(true)).get().await? {
        if user.has_permission_to(permission).await? {
            found.push(user);
        }
    }

    Ok(found)
}

impl Notification {
    pub async fn unread_count(user_id: u64) -> laravel::Result<u64> {
        Notification::query()
            .filter(Notification::user_id.eq(user_id) & Notification::read_at.is_null())
            .count()
            .await
    }

    pub async fn mark_all_read(user_id: u64) -> laravel::Result<()> {
        db::table("notifications")
            .filter(db::col("user_id").eq(user_id) & db::col("read_at").is_null())
            .update(db::values! { read_at: laravel::now().timestamp() })
            .await?;

        Ok(())
    }
}
