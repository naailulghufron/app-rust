# Security controls

This document maps the application's security features to **ISO/IEC 27001:2022 Annex A** and **OWASP ASVS 4.0.3**, and lists what the organization must still do itself.

ISO 27001 certifies an organization's information security management system (ISMS): its policies, risk assessment, people, suppliers and physical security. Software can't be certified on its own. This application implements the technical controls an ISMS expects from a business system, and produces evidence for them: the audit log, access reviews and backups.

The verification commands are at the end of this document.

## Access control and identity

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Role-based access control, with roles and permissions stored in the database | `src/models/{role,permission}.rs`, `permission(..)` middleware | 5.15, 8.2, 8.3 | V4.1, V4.2 |
| Every protected route checks a permission on the server. The UI hides controls, but the server still enforces them | `src/routes/web.rs` | 8.3 | 4.1.1, 4.1.3 |
| Least privilege: Super Admin is the only role that may restore backups or manage other Super Admins | `src/http/handlers/users.rs`, seeder | 8.2 | 4.1.3 |
| Users can't change their own roles or disable or delete themselves, so nobody can lock out the last administrator by accident | `users.rs` | 5.3 | 4.2.1 |
| Accounts can be disabled. A disabled account can't sign in, and its active sessions end on the next request | `account_guard` middleware, `session.rs` | 5.18 | 3.3.1 |
| Access review: the user list shows status, roles and last login (time and IP) | `Users/Index.vue` | 5.18 | 7.1.3 |
| Denied requests (403) are logged with the user, the path and the missing permission | `permission` middleware | 8.15, 8.16 | 7.2.2 |

## Authentication

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Password policy for every form that sets a password: at least 12 characters, with upper and lower case, a number and a symbol | `PasswordRule` in `src/app.rs` | 5.17, 8.5 | 2.1.1, 2.1.7 |
| Passwords are hashed with bcrypt and rehashed automatically when the cost changes | framework | 8.5, 8.24 | 2.4.1 |
| Passwords never appear in logs. The `Password` type redacts itself | framework | 8.11 | 7.1.1 |
| Lockout: by default 5 wrong passwords lock the account for 15 minutes (configurable). An administrator can unlock it | `session.rs`, `SecuritySettings` | 8.5 | 2.2.1 |
| Rate limit of 5 attempts per minute for each email and IP pair | `session.rs` | 8.5 | 2.2.1 |
| A password set by an administrator must be changed at next login | `account_guard`, `must_change_password` | 5.17 | 2.1.6 |
| The current password is required to change your password or to restore a backup | `settings/password.rs`, `backup_restores.rs` | 5.17, 8.5 | 2.1.6, 4.3.3 |
| Changing a password signs out every other session | framework `update_password` | 8.5 | 3.3.3 |
| Error messages don't reveal whether an email address exists | `session.rs` | 8.5 | 2.2.1 |

## Central identity (System Settings)

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Microsoft 365 / Entra ID single sign-on, configured in the UI: OAuth 2.0 authorization code with PKCE (S256), a one-time `state` compared in constant time, single tenant only (`common` is refused), an allowed-domain list, and optional automatic accounts with a default role | `src/sso.rs`, `microsoft_login.rs` | 5.16, 8.5 | 2.10, 3.5, 51.4 |
| Active Directory / LDAP sign-in. The user is found with a read-only service account, then the app binds as that user. Login names are escaped (no LDAP injection), empty passwords are refused (no anonymous bind), and StartTLS or LDAPS is supported | `src/directory.rs` | 5.16, 8.5, 8.24 | 2.10, 5.3.7, 9.2 |
| The directory service account's password, the Microsoft client secret and the SMTP password are encrypted with `APP_KEY` in the database. They're write-only in the UI (only the last 4 characters are shown) and kept out of the logs. The secret's expiry date is tracked and warned about | `LdapSettings`, `MicrosoftSettings` | 5.17, 8.24 | 2.10.4, 6.4 |
| Accounts from SSO or the directory can't sign in with a local password. Disable, lock and roles still apply to them | `session.rs` | 5.18 | 2.10 |
| A directory outage shows "unreachable" and is logged. It never counts as a failed password | `session.rs` | 8.16 | 7.2 |
| Lockout limits and log retention are configurable on System Settings → Security. Every settings change is logged | `SecuritySettings` | 8.5, 8.15 | 2.2, 7.1 |

## Notifications

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Users are told about security events on their account (lockout, password change, role change), in the app and by email | `models/notification.rs` | 5.24, 6.8 | 2.2.3, 2.5.5 |
| Administrators are told about failed backups, audit-log tampering and an expiring SSO secret | `src/console` | 8.13, 8.15, 8.16 | 7.2 |
| Email goes over SMTP with STARTTLS or TLS (rustls). It's sent from the queue, and the content is HTML-escaped | `src/mailer.rs`, `jobs/send_email.rs` | 8.24 | 9.2.1, 5.3.1 |
| Notifications are private: requests for another user's notification return 404 | `notifications.rs`, `notification_reads.rs` | 8.3 | 4.2.1 |

## Session management

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Sessions expire after 30 minutes of inactivity | `SESSION_LIFETIME=30` | 8.5 | 3.3.2 |
| Session data is encrypted at rest | `SESSION_ENCRYPT=true` | 8.24 | 3.2.3 |
| The session ID is regenerated at login and logout | framework | 8.5 | 3.2.1 |
| The cookie is HttpOnly and SameSite=Lax, and Secure automatically when `APP_URL` uses https | framework | 8.5 | 3.4.1 to 3.4.3 |
| Logout clears Inertia's encrypted history, so the back button can't show protected pages | `session.rs`, `encrypt_history(true)` | 8.5 | 3.3.1 |
| CSRF protection on every web route | framework `PreventRequestForgery` | 8.26 | 4.2.2 |

## Logging and monitoring

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Activity log of security events: logins, failures, lockouts, password changes, role, user and backup changes, and denied access | `LogEntry::activity*` | 8.15 | 7.1.3, 7.2.1 |
| Tamper evidence: every entry stores a SHA-256 hash of the previous entry. Changing or deleting an entry breaks the chain | `LogEntry::append`, `verify_chain` | 8.15 | 7.3.3 |
| Integrity is checked daily at 02:00, with the `laravel logs:verify` command, or with the "Verify integrity" button on Logs | `src/console` | 8.15, 8.16 | 7.3.3 |
| Central collector for other applications, with one hashed API key per source | `/api/logs`, `log_sources` | 8.15 | 7.1.4 |
| Retention: logs older than the retention set on System Settings → Security (default 90 days) are deleted daily | `prune_logs` | 8.10, 8.15 | 7.1 |

## Data protection and resilience

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| Backups are encrypted at rest with `APP_KEY` (AES via the framework's crypt) | `src/backups.rs` | 8.13, 8.24 | 6.2.1, 8.1.6 |
| Scheduled backups with a configurable frequency and retention. The last run status is visible | Backups page | 8.13 | 8.1.6 |
| Restore runs in a single transaction, so nothing changes if it fails. It requires re-authentication and Super Admin | `backups::restore` | 8.13 | 4.3.3 |
| Every query uses bound parameters. Dynamic table names in backups are read from `information_schema` and always quoted | everywhere, `backups.rs` | 8.28 | 5.3.4 |
| Request input is typed, which prevents mass assignment | `#[laravel::input]` structs | 8.28 | 5.1.2 |
| Secrets such as the password hash and remember token can't be serialized to the browser | `#[serde(skip)]`, framework | 8.11 | 8.3.1 |

## Secure configuration and headers

| Feature | Where | ISO 27001 | ASVS |
|---|---|---|---|
| `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff` | framework | 8.9 | 14.4.4, 14.4.7 |
| `Content-Security-Policy` (no inline scripts, `frame-ancestors 'self'`). Sent outside local development, because Vite's dev server needs exceptions | `security_headers` | 8.9, 8.23 | 14.4.3 |
| `Referrer-Policy`, `Permissions-Policy`, `Cross-Origin-Opener-Policy` | `security_headers` | 8.9 | 14.4.5, 14.4.6 |
| `Strict-Transport-Security` on HTTPS requests | `security_headers` | 8.24 | 9.1.1 |
| `Cache-Control: no-store` on signed-in pages | `security_headers` | 8.11 | 8.2.1 |
| No third-party CDNs. Fonts and libraries are bundled into the app | `@fontsource/inter`, Vite | 5.23, 8.9 | 14.2.3 |

## Stack-specific practices

**Rust**
- `#![forbid(unsafe_code)]` in `src/lib.rs`, so the application crate can't contain `unsafe`.
- The type system blocks whole classes of bugs. Unvalidated input never reaches a handler, and secrets have non-serializable types.
- Raw SQL with dynamic identifiers must be wrapped in sqlx's `AssertSqlSafe`, which makes each case visible in review. There is exactly one module that does this: `backups.rs`.
- `cargo clippy --all-targets` stays warning-free.

**JavaScript / TypeScript**
- Strict TypeScript, checked with `vue-tsc --noEmit`.
- Linting with `vp check`, which fails on warnings.
- `npm run audit:js` reports runtime dependency vulnerabilities. It found 0 at the time of writing, after removing the unused `vgpu` starter dependency.
- The CSP blocks `eval` and inline scripts in production.

**Vue**
- Templates escape all output by default. There is **no `v-html`** in the codebase. The paginator decodes its two entities by hand instead.
- `SelectBox` and `DatePicker` render user text as text nodes, and remote options go through the same escaping.
- Hiding a button in the UI is a convenience, not a control. Every action is authorized again on the server.

## Deployment checklist (production)

- `APP_ENV=production`, `APP_DEBUG=false`, and a unique `APP_KEY` stored in a secrets manager. **Losing `APP_KEY` makes encrypted backups unrecoverable.**
- `APP_URL=https://…`, behind TLS 1.2 or newer. Configure trusted proxies if TLS terminates at a load balancer.
- Database user with least privilege, plus encrypted disks and database backups.
- Run the scheduler (`laravel schedule:run` every minute), so backups, log retention and the integrity check actually run.
- Copy backups off the server (ISO 8.13). Test a restore regularly and record the result.
- Send the server's stderr and tracing output to central monitoring, and alert on `logs.tampered` and repeated `auth.locked` events.

## Organizational controls (outside the application)

These Annex A areas need ISMS work by the organization, not code:

- **5.1 to 5.37 Organizational:** security policy, roles and responsibilities, asset inventory, risk assessment and treatment, supplier security, incident management process, legal and contractual requirements, and business continuity.
- **6.1 to 6.8 People:** screening, awareness training, disciplinary process, confidentiality agreements, and joiner, mover and leaver procedures. The app's disable-account and access-review features support the leaver and review steps.
- **7.1 to 7.14 Physical:** secure areas, equipment and media handling.
- **Periodic activities:** access reviews (use the Users page), restore tests, log reviews, dependency audits, and penetration tests.

## Not yet implemented (recommended next steps)

- **Multi-factor authentication** (ASVS 2.7 and 2.8, ISO 8.5). TOTP or WebAuthn, at least for administrators.
- **Password breach checking** against a known-breached list (ASVS 2.1.7).
- **Re-authentication before other sensitive actions**, such as role changes (ASVS 4.3.3).
- **Writing the audit log to a separate, append-only store**, such as a SIEM or WORM storage, to complement the hash chain.
- **`cargo audit` / `cargo deny` in CI** for Rust dependency advisories. Install them with `cargo install cargo-audit cargo-deny`.

## Verifying

```sh
cargo test                 # includes tests/security.rs
cargo clippy --all-targets
npm run types:check && npm run check
npm run audit:js
laravel logs:verify        # audit log hash chain
```
