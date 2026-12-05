use laravel::console::{Console, command};

use crate::backups;

/// Back up the database to storage/app/private/backups.
#[command("backup:run")]
async fn backup_run(console: &mut Console) -> laravel::Result<()> {
    let name = backups::create().await?;
    console.info(format!("Backup created: {name}"));

    Ok(())
}

/// Replace all application data with a backup's contents.
#[command("backup:restore")]
async fn backup_restore(name: String, #[arg(long)] force: bool, console: &mut Console) -> laravel::Result<u8> {
    if !backups::is_valid_name(&name) {
        console.error(format!("`{name}` is not a backup file name."));
        return Ok(1);
    }

    if !force
        && !console
            .confirm("This replaces ALL application data. Continue?")
            .default(false)
            .await?
    {
        return Ok(1);
    }

    backups::restore(&name).await?;
    console.info(format!("Restored {name}"));

    Ok(0)
}
