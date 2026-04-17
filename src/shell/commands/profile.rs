use anyhow::Result;

use crate::shell::fs::read_profile;
use crate::shell::paths::Paths;

pub fn run() -> Result<()> {
    let paths = Paths::resolve()?;
    paths.ensure_root()?;
    let profile = read_profile(&paths.profile_path())?;
    println!("{}", serde_json::to_string_pretty(&profile)?);
    Ok(())
}
