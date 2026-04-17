use std::path::Path;

use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};

use crate::core::history_ops::format_jsonl_line;
use crate::core::profile_ops::{apply_complete, CompletionOutcome};
use crate::core::prompt::{render_review_prompt, REVIEW_PROMPT_TEMPLATE};
use crate::core::takeaways::{
    format_takeaway_log_line, parse_takeaway_log, parse_takeaways, render_recent_takeaways,
};
use crate::core::types::{Difficulty, ReviewContext, ReviewTakeaways};
use crate::shell::commands::load_config;
use crate::shell::fs::{
    append_history_line, append_takeaway_line, read_profile, read_takeaways, write_profile,
};
use crate::shell::harness::harness_for;
use crate::shell::paths::Paths;

const RECENT_TAKEAWAY_WINDOW: usize = 10;

pub fn run(date_override: Option<&str>) -> Result<()> {
    let paths = Paths::resolve()?;
    paths.ensure_root()?;

    let profile = read_profile(&paths.profile_path())?;

    let target_dir_name: String = match date_override {
        Some(d) => find_problem_dir_by_date(&paths.problems_dir(), d)?,
        None => match &profile.current {
            Some(c) => c.dir_name.clone(),
            None => return Err(anyhow!("no current problem — run `rlc fetch` first")),
        },
    };

    let problem_dir = paths.problems_dir().join(&target_dir_name);

    let readme = std::fs::read_to_string(problem_dir.join("README.md"))
        .with_context(|| format!("reading {}", problem_dir.join("README.md").display()))?;
    let solution = std::fs::read_to_string(problem_dir.join("src/lib.rs"))
        .with_context(|| format!("reading {}", problem_dir.join("src/lib.rs").display()))?;
    let metadata_raw = std::fs::read_to_string(problem_dir.join(".rlc.json"))
        .with_context(|| format!("reading {}", problem_dir.join(".rlc.json").display()))?;
    let metadata: serde_json::Value =
        serde_json::from_str(&metadata_raw).context("parsing .rlc.json")?;

    let profile_json = serde_json::to_string_pretty(&profile)?;
    let title = metadata["title"]
        .as_str()
        .unwrap_or("(unknown)")
        .to_string();
    let slug = metadata["slug"].as_str().unwrap_or("").to_string();
    let date = metadata["date"].as_str().unwrap_or("").to_string();
    let difficulty = parse_difficulty_label(metadata["difficulty"].as_str().unwrap_or("easy"));
    let tags: Vec<String> = metadata["tags"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    // Load the rolling takeaway log and render its themes into the prompt.
    let takeaways_raw = read_takeaways(&paths.takeaways_path())?;
    let recent_sets = parse_takeaway_log(&takeaways_raw)
        .context("parsing takeaways.jsonl — remove the offending line or delete the file to reset")?;
    let recent_takeaways = render_recent_takeaways(&recent_sets, RECENT_TAKEAWAY_WINDOW);

    let ctx = ReviewContext {
        problem_title: title.clone(),
        problem_difficulty: difficulty,
        problem_readme: readme,
        solution_source: solution.clone(),
        profile_json,
        tags,
        recent_takeaways,
    };

    let prompt = render_review_prompt(REVIEW_PROMPT_TEMPLATE, &ctx);

    let cfg = load_config(&paths.config_path())?;
    let harness = harness_for(&cfg.harness);

    println!("Running review through configured harness…");
    let review_md = harness
        .review(&prompt)
        .map_err(|e| anyhow!("harness error: {e}"))?;

    let review_path = problem_dir.join("review.md");
    std::fs::write(&review_path, &review_md)
        .with_context(|| format!("writing {}", review_path.display()))?;
    println!("Review written: {}", review_path.display());

    // Extract and persist the structured takeaways for future reviews to build on.
    let parsed = parse_takeaways(&review_md);
    if !parsed.is_empty() && !slug.is_empty() && !date.is_empty() {
        let n = parsed.len();
        let set = ReviewTakeaways {
            date: date.clone(),
            slug: slug.clone(),
            takeaways: parsed,
        };
        let line = format_takeaway_log_line(&set)?;
        append_takeaway_line(&paths.takeaways_path(), &line)?;
        println!("Logged {n} takeaway(s).");
    } else {
        eprintln!(
            "note: no structured takeaways were parsed from the review — \
             the agent may have skipped the `## Takeaways` section."
        );
    }

    let is_current = profile
        .current
        .as_ref()
        .map(|c| c.dir_name.as_str() == target_dir_name.as_str())
        .unwrap_or(false);
    if is_current {
        let started_at = profile.current.as_ref().unwrap().started_at.clone();
        let now = Utc::now();
        let duration = duration_minutes_between(&started_at, &now)?;
        let loc = solution
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count() as u64;

        if let Some(CompletionOutcome {
            profile: updated,
            entry,
        }) = apply_complete(profile, title, now.to_rfc3339(), duration, loc)
        {
            write_profile(&paths.profile_path(), &updated)?;
            append_history_line(&paths.history_path(), &format_jsonl_line(&entry)?)?;
            println!("Logged to history. Streak advances.");
        }
    }

    Ok(())
}

fn parse_difficulty_label(s: &str) -> Difficulty {
    match s {
        "medium" => Difficulty::Medium,
        "hard" => Difficulty::Hard,
        _ => Difficulty::Easy,
    }
}

fn duration_minutes_between(started_at_rfc: &str, now: &DateTime<Utc>) -> Result<u64> {
    let started = DateTime::parse_from_rfc3339(started_at_rfc)
        .context("parsing started_at timestamp")?
        .with_timezone(&Utc);
    let secs = now
        .signed_duration_since(started)
        .num_seconds()
        .max(0) as u64;
    Ok(secs / 60)
}

fn find_problem_dir_by_date(problems_dir: &Path, date: &str) -> Result<String> {
    let entries =
        std::fs::read_dir(problems_dir).context("listing ~/.rlc/problems")?;
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(date) {
            return Ok(name);
        }
    }
    Err(anyhow!("no problem directory starts with `{date}`"))
}
