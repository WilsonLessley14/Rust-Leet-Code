use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::core::types::{FileLayout, Profile};

pub fn read_to_string_or_default(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

pub fn read_profile(path: &Path) -> Result<Profile> {
    let content = read_to_string_or_default(path)?;
    if content.trim().is_empty() {
        return Ok(Profile::default());
    }
    serde_json::from_str(&content).context("parsing profile.json")
}

pub fn write_profile(path: &Path, profile: &Profile) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(profile).context("serializing profile")?;
    fs::write(path, content).with_context(|| format!("writing {}", path.display()))
}

pub fn read_history(path: &Path) -> Result<String> {
    read_to_string_or_default(path)
}

pub fn append_jsonl_line(path: &Path, line: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening {} for append", path.display()))?;
    writeln!(file, "{line}")?;
    Ok(())
}

pub fn append_history_line(path: &Path, line: &str) -> Result<()> {
    append_jsonl_line(path, line)
}

pub fn read_takeaways(path: &Path) -> Result<String> {
    read_to_string_or_default(path)
}

pub fn append_takeaway_line(path: &Path, line: &str) -> Result<()> {
    append_jsonl_line(path, line)
}

pub fn apply_layout(base_dir: &Path, layout: &FileLayout) -> Result<PathBuf> {
    let problem_dir = base_dir.join(&layout.dir_name);
    fs::create_dir_all(&problem_dir)?;
    for file in &layout.files {
        let full_path = problem_dir.join(&file.path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full_path, &file.content)
            .with_context(|| format!("writing {}", full_path.display()))?;
    }
    Ok(problem_dir)
}
