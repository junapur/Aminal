#![allow(dead_code)]

use std::fs;
use std::path::{self, Path};

use color_eyre::Result;
use color_eyre::eyre::{WrapErr, bail};
use confique::Config as _;
use jiff::Span;
use jiff::civil::Time;
use jiff::tz::TimeZone;
use url::Url;

#[derive(Debug, confique::Config)]
#[config(layer_attr(serde(deny_unknown_fields)))]
pub struct Config {
    #[config(nested)]
    pub discord: Discord,
    #[config(nested)]
    pub schedule: Schedule,
}

#[derive(Debug, confique::Config)]
#[config(layer_attr(serde(deny_unknown_fields)))]
pub struct Discord {
    /// Discord webhook URL, e.g. "https://discord.com/api/webhooks/ID/TOKEN".
    pub webhook: Url,
    /// Message before the embed, e.g. "<@&ROLE_ID>" or "Animal of the Day".
    pub content: Option<String>,
}

#[derive(Debug, confique::Config)]
#[config(layer_attr(serde(deny_unknown_fields)))]
pub struct Schedule {
    /// Time of day to post, in `timezone`, e.g. "09:00" or "17:30".
    #[config(default = "12:00")]
    pub time: Time,
    /// How often to post, e.g. "1 day", "12 hours", or "1 week".
    #[config(default = "1 day")]
    pub every: Span,
    /// Time zone for `time`, e.g. "America/New_York" or "Europe/London".
    #[config(default = "UTC", deserialize_with = jiff::fmt::serde::tz::required::deserialize)]
    pub timezone: TimeZone,
}

impl Config {
    pub const PATH: &str = "aminal.toml";

    pub fn template() -> String {
        confique::toml::template::<Self>(Default::default())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path::absolute(path.as_ref()).wrap_err("failed to resolve config path")?;
        let shown = path.display();

        if !path.exists() {
            fs::write(&path, Self::template())
                .wrap_err_with(|| format!("failed to write config template at {shown}"))?;

            bail!(
                "no config file was found, so a template was created at {shown}; \
                 fill in the required values, then restart"
            );
        }

        let file = confique::File::new(&path)
            .and_then(|f| f.required().load())
            .wrap_err_with(|| format!("failed to load config at {shown}"))?;

        Self::builder()
            .layer(file)
            .load()
            .wrap_err_with(|| format!("invalid config at {shown}"))
    }
}

#[cfg(test)]
mod tests {
    use confique::Layer as _;

    use super::Config;

    #[test]
    fn defaults_are_valid() {
        <Config as confique::Config>::Layer::default_values();
    }
}
