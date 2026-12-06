use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{GeneralSettings, SettingsGroup, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let (roles, permissions) = match &user {
            Some(user) => (user.role_names().await?, user.permission_names().await?),
            None => (Vec::new(), Vec::new()),
        };

        let settings = GeneralSettings::load().await?;

        Ok(props! {
            name => settings.app_name.clone(),
            settings => settings,
            auth => json!({ "user": user, "roles": roles, "permissions": permissions }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
