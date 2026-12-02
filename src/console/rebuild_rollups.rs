use laravel::console::{Console, command};

use crate::actions::{retention, rollups};

/// Rebuild the daily uptime rollups from the raw check results that are still kept.
#[command("rollups:rebuild")]
async fn rebuild_rollups(console: &mut Console) -> laravel::Result<()> {
    let from = retention::results_cutoff()?;
    let rebuilt = rollups::rebuild(from).await?;

    console.success(format!("Rebuilt {rebuilt} daily rollups since {from}."));

    Ok(())
}
