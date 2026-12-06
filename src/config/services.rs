use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Microsoft Entra ID app registration, for "Sign in with Microsoft".
#[derive(Debug, Clone, Section)]
pub struct Microsoft {
    #[env("MICROSOFT_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("MICROSOFT_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    #[env("MICROSOFT_TENANT", default = "common")]
    pub tenant: String,
}
