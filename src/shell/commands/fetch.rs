use anyhow::{Context, Result};
use chrono::Utc;

use crate::core::html::html_to_markdown;
use crate::core::leetcode_parse::parse_daily_response;
use crate::core::profile_ops::apply_fetch;
use crate::core::scaffold::render_problem_files;
use crate::shell::fs::{apply_layout, read_profile, write_profile};
use crate::shell::http::fetch_daily_problem_json;
use crate::shell::paths::Paths;

pub fn run() -> Result<()> {
    let paths = Paths::resolve()?;
    paths.ensure_root()?;

    let json = fetch_daily_problem_json().context("fetching daily problem")?;
    let (problem, date) = parse_daily_response(&json).context("parsing LeetCode response")?;
    let readme_md = html_to_markdown(&problem.content_html);

    let layout = render_problem_files(&problem, &date, &readme_md);
    let problem_dir = apply_layout(&paths.problems_dir(), &layout)?;

    let profile = read_profile(&paths.profile_path())?;
    let now = Utc::now().to_rfc3339();
    let profile = apply_fetch(
        profile,
        &problem,
        layout.dir_name.clone(),
        date.clone(),
        now,
    );
    write_profile(&paths.profile_path(), &profile)?;

    println!(
        "Fetched daily problem: {} ({})",
        problem.title,
        problem.difficulty.as_str()
    );
    println!("Scaffolded: {}", problem_dir.display());
    println!("Link: {}", problem.link);
    Ok(())
}
