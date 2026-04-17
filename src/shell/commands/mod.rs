pub mod fetch;
pub mod profile;
pub mod review;
pub mod status;
pub mod today;

use std::path::Path;

use anyhow::{Context, Result};

use crate::core::config::parse_config;
use crate::core::types::Config;
use crate::shell::fs::read_to_string_or_default;

pub fn load_config(path: &Path) -> Result<Config> {
    let content = read_to_string_or_default(path)?;
    parse_config(&content).context("parsing config.toml")
}
