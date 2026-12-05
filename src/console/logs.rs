use laravel::console::{Console, command};

use crate::models::{ChainStatus, LogEntry};

/// Verify the audit log hash chain has not been altered.
#[command("logs:verify")]
async fn logs_verify(console: &mut Console) -> laravel::Result<u8> {
    match LogEntry::verify_chain().await? {
        ChainStatus::Intact { checked } => {
            console.info(format!("Audit log intact: {checked} entries verified."));
            Ok(0)
        }
        ChainStatus::Broken { checked, entry_id } => {
            console.error(format!(
                "Audit log altered at entry #{entry_id} ({checked} entries verified before it)."
            ));
            Ok(1)
        }
    }
}
