use std::path::PathBuf;

use anyhow::{Context, Result};

pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn resolve() -> Result<Self> {
        let home = dirs::home_dir().context("could not resolve home directory")?;
        Ok(Self {
            root: home.join(".rlc"),
        })
    }

    pub fn profile_path(&self) -> PathBuf {
        self.root.join("profile.json")
    }

    pub fn history_path(&self) -> PathBuf {
        self.root.join("history").join("log.jsonl")
    }

    pub fn takeaways_path(&self) -> PathBuf {
        self.root.join("history").join("takeaways.jsonl")
    }

    pub fn problems_dir(&self) -> PathBuf {
        self.root.join("problems")
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("config.toml")
    }

    pub fn ensure_root(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root).context("creating ~/.rlc root")?;
        std::fs::create_dir_all(self.root.join("history")).context("creating ~/.rlc/history")?;
        std::fs::create_dir_all(self.problems_dir()).context("creating ~/.rlc/problems")?;
        Ok(())
    }
}
