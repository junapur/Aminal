#![allow(dead_code)]

use std::fmt::{self, Write as _};

use color_eyre::eyre::WrapErr;
use color_eyre::{Result, Section, SectionExt};
use confique::Config as _;
use confique::meta::{Expr, FieldKind, LeafKind, Meta};
use jiff::Span;
use jiff::civil::Time;
use jiff::tz::TimeZone;
use url::Url;

#[derive(Debug, confique::Config)]
pub struct Config {
    #[config(nested)]
    pub discord: Discord,
    #[config(nested)]
    pub schedule: Schedule,
}

#[derive(Debug, confique::Config)]
pub struct Discord {
    /// Your Discord webhook URL, e.g. "https://discord.com/api/webhooks/ID/TOKEN".
    #[config(env = "AMINAL_WEBHOOK")]
    pub webhook: Url,
    /// Some message content to add before the embed, e.g. "<@&ROLE_ID>".
    #[config(env = "AMINAL_CONTENT")]
    pub content: Option<String>,
}

#[derive(Debug, confique::Config)]
pub struct Schedule {
    /// The time of day to post, in `AMINAL_TIMEZONE`, e.g. "09:00" or "17:30".
    #[config(env = "AMINAL_TIME", default = "12:00")]
    pub time: Time,
    /// How often to post, e.g. "1 day", "12 hours", or "1 week".
    #[config(env = "AMINAL_EVERY", default = "1 day")]
    pub every: Span,
    /// The time zone for `AMINAL_TIME`, e.g. "America/New_York" or "UTC".
    #[config(env = "AMINAL_TIMEZONE", default = "UTC", deserialize_with = jiff::fmt::serde::tz::required::deserialize)]
    pub timezone: TimeZone,
}

impl Config {
    pub fn load() -> Result<Self> {
        Self::builder()
            .env()
            .load()
            .wrap_err("failed to load config from environment variables")
            .with_section(|| Self::template().header("Expected environment variables:"))
    }

    pub fn template() -> String {
        let mut out = String::new();
        write_env_template(&Self::META, &mut out).unwrap();
        out
    }
}

fn write_env_template(meta: &Meta, out: &mut String) -> fmt::Result {
    for field in meta.fields {
        match field.kind {
            FieldKind::Nested { meta } => {
                writeln!(out, "# --- {} ---\n", field.name)?;
                write_env_template(meta, out)?;
            },
            FieldKind::Leaf { env: None, .. } => {},
            FieldKind::Leaf {
                env: Some(env),
                kind,
            } => {
                for line in field.doc {
                    writeln!(out, "# {}", line.trim())?;
                }
                match kind {
                    LeafKind::Required {
                        default: Some(expr),
                    } => {
                        let value = format_expr(&expr);
                        writeln!(out, "# Default: {value}")?;
                        writeln!(out, "# {env}={value}")?;
                    },
                    LeafKind::Required { default: None } => {
                        writeln!(out, "# Required!")?;
                        writeln!(out, "{env}=")?;
                    },
                    LeafKind::Optional => {
                        writeln!(out, "# Optional.")?;
                        writeln!(out, "# {env}=")?;
                    },
                }
                writeln!(out)?;
            },
        }
    }
    Ok(())
}

fn format_expr(expr: &Expr) -> String {
    match expr {
        Expr::Str(s) if s.contains(char::is_whitespace) => format!("\"{s}\""),
        Expr::Str(s) => s.to_string(),
        Expr::Integer(i) => i.to_string(),
        Expr::Float(f) => f.to_string(),
        Expr::Bool(b) => b.to_string(),
        _ => String::new(),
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
