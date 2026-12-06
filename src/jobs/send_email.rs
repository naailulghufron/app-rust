use laravel::queue::{Queueable, job};

use crate::mailer;
use crate::models::{MailSettings, SettingsGroup};

/// Sends one notification email over SMTP from a queue worker, so requests never wait on the mail server.
#[derive(Queueable)]
pub struct SendEmail {
    pub to: String,
    pub name: String,
    pub subject: String,
    pub body: String,
    pub url: Option<String>,
}

#[job]
impl SendEmail {
    async fn handle(self) -> laravel::Result<()> {
        let settings = MailSettings::load().await?;
        if !settings.enabled {
            return Ok(());
        }

        mailer::send(
            &settings,
            &self.to,
            &self.name,
            &self.subject,
            &self.body,
            self.url.as_deref(),
        )
        .await
    }
}
