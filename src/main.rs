mod config;
mod logging;

use color_eyre::Result;

use crate::config::Config;

fn main() -> Result<()> {
    logging::init_logging()?;

    let config = Config::load()?;

    tracing::info!(
        webhook = %config.discord.webhook,
        time = %config.schedule.time.strftime("%H:%M"),
        every = %config.schedule.every.to_friendly(),
        timezone = config.schedule.timezone.iana_name().unwrap_or("custom"),
        "loaded config",
    );

    Ok(())
}
