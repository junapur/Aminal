use std::io::{self, IsTerminal};

use color_eyre::Result;
use color_eyre::eyre::WrapErr;
use tracing_error::ErrorLayer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, fmt};

pub fn init_logging() -> Result<()> {
    color_eyre::install()?;

    let filter_layer = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env()
        .wrap_err_with(|| format!("failed to parse filter from {}", EnvFilter::DEFAULT_ENV))?;

    let format_layer = fmt::layer()
        .compact()
        .with_file(cfg!(debug_assertions))
        .with_line_number(cfg!(debug_assertions))
        .with_ansi(io::stdout().is_terminal());

    let error_layer = ErrorLayer::default();

    tracing_subscriber::registry()
        .with(filter_layer)
        .with(format_layer)
        .with(error_layer)
        .try_init()
        .wrap_err("failed to init tracing subscriber")?;

    Ok(())
}
