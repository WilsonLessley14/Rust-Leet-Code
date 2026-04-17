use anyhow::{anyhow, Result};

use crate::shell::fs::read_profile;
use crate::shell::paths::Paths;

pub fn run() -> Result<()> {
    let paths = Paths::resolve()?;
    let profile = read_profile(&paths.profile_path())?;
    match profile.current {
        Some(c) => {
            let dir = paths.problems_dir().join(&c.dir_name);
            println!("{}", dir.display());
            Ok(())
        }
        None => Err(anyhow!("no current problem — run `rlc fetch` first")),
    }
}
