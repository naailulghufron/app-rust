//! Outgoing email over SMTP, with the server configured on System Settings → Email.

use std::time::Duration;

use lettre::message::{Mailbox, MultiPart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::models::{GeneralSettings, MailSettings, SettingsGroup};

pub async fn send(
    settings: &MailSettings,
    to: &str,
    name: &str,
    subject: &str,
    body: &str,
    url: Option<&str>,
) -> laravel::Result<()> {
    let general = GeneralSettings::load().await?;
    let link = url.map(|path| {
        if path.starts_with("http") {
            path.to_string()
        } else {
            format!("{}{path}", laravel::config().app.url.trim_end_matches('/'))
        }
    });

    let from: Mailbox = format!("{} <{}>", quote(&settings.from_name), settings.from_address)
        .parse()
        .map_err(|error| laravel::Error::msg(format!("Invalid sender address: {error}")))?;
    let recipient: Mailbox = format!("{} <{to}>", quote(name))
        .parse()
        .map_err(|error| laravel::Error::msg(format!("Invalid recipient address: {error}")))?;

    let text = match &link {
        Some(link) => format!("{body}\n\nOpen: {link}\n\n— {}", general.app_name),
        None => format!("{body}\n\n— {}", general.app_name),
    };

    let message = Message::builder()
        .from(from)
        .to(recipient)
        .subject(subject)
        .multipart(MultiPart::alternative_plain_html(
            text,
            html(&general.app_name, subject, body, link.as_deref()),
        ))
        .map_err(|error| laravel::Error::msg(format!("Couldn't build the email: {error}")))?;

    transport(settings)?
        .send(message)
        .await
        .map_err(|error| laravel::Error::msg(format!("SMTP error: {error}")))?;

    Ok(())
}

fn transport(settings: &MailSettings) -> laravel::Result<AsyncSmtpTransport<Tokio1Executor>> {
    if settings.host.trim().is_empty() || settings.from_address.trim().is_empty() {
        return Err(laravel::Error::msg("Set the SMTP host and sender address first."));
    }

    let tls = || {
        TlsParameters::new(settings.host.clone()).map_err(|error| laravel::Error::msg(format!("TLS error: {error}")))
    };
    let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(settings.host.trim())
        .port(settings.port)
        .timeout(Some(Duration::from_secs(settings.timeout_seconds.clamp(2, 60))));

    builder = match settings.encryption.as_str() {
        "tls" => builder.tls(Tls::Wrapper(tls()?)),
        "none" => builder.tls(Tls::None),
        _ => builder.tls(Tls::Required(tls()?)),
    };

    if !settings.username.is_empty() {
        let password = settings.password()?.unwrap_or_default();
        builder = builder.credentials(Credentials::new(settings.username.clone(), password));
    }

    Ok(builder.build())
}

/// The display name in quotes, so commas or angle brackets in it can't break the address.
fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace(['"', '\\', '\r', '\n'], ""))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn html(app: &str, subject: &str, body: &str, link: Option<&str>) -> String {
    let button = link
        .map(|link| {
            format!(
                r#"<p style="margin:24px 0 0"><a href="{}" style="background:#0a6ed1;color:#fff;text-decoration:none;padding:8px 16px;border-radius:4px;font-size:13px">Open in {}</a></p>"#,
                escape(link),
                escape(app)
            )
        })
        .unwrap_or_default();

    format!(
        r#"<!doctype html><html><body style="margin:0;background:#f2f4f7;font-family:Segoe UI,Arial,sans-serif;color:#1d2733">
<table width="100%" cellpadding="0" cellspacing="0" style="padding:24px 12px"><tr><td align="center">
<table width="100%" cellpadding="0" cellspacing="0" style="max-width:560px;background:#fff;border:1px solid #dfe3e8;border-radius:4px">
<tr><td style="background:#1b2430;color:#fff;padding:12px 20px;font-size:14px;font-weight:600">{app}</td></tr>
<tr><td style="padding:20px"><h1 style="margin:0 0 12px;font-size:17px">{subject}</h1>
<p style="margin:0;font-size:13px;line-height:1.6;white-space:pre-line">{body}</p>{button}</td></tr>
<tr><td style="border-top:1px solid #dfe3e8;padding:10px 20px;font-size:11px;color:#64707d">Sent by {app}. Change which emails you get under My account → Notifications.</td></tr>
</table></td></tr></table></body></html>"#,
        app = escape(app),
        subject = escape(subject),
        body = escape(body),
    )
}
