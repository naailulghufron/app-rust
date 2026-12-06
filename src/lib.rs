#![forbid(unsafe_code)]

mod app;
pub mod avatars;
pub mod backups;
pub mod config;
mod console;
pub mod directory;
pub mod events;
pub mod http;
pub mod jobs;
pub mod listeners;
pub mod mailer;
pub mod models;
pub mod records;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod sso;
pub mod testing;

pub use app::{configure, create};
