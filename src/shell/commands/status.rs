use anyhow::Result;
use chrono::Local;

use crate::core::history_ops::parse_jsonl;
use crate::core::stats::compute_stats;
use crate::shell::fs::read_history;
use crate::shell::paths::Paths;

pub fn run() -> Result<()> {
    let paths = Paths::resolve()?;
    paths.ensure_root()?;

    let jsonl = read_history(&paths.history_path())?;
    let entries = parse_jsonl(&jsonl)?;
    let today = Local::now().date_naive();
    let stats = compute_stats(&entries, today);

    println!(
        "Problems solved: {} (easy {}, medium {}, hard {})",
        stats.total, stats.easy, stats.medium, stats.hard
    );
    println!("Current streak: {} day(s)", stats.current_streak);
    if let Some(m) = stats.avg_minutes_easy {
        println!("Avg minutes (easy):   {m:.1}");
    }
    if let Some(m) = stats.avg_minutes_medium {
        println!("Avg minutes (medium): {m:.1}");
    }
    if let Some(m) = stats.avg_minutes_hard {
        println!("Avg minutes (hard):   {m:.1}");
    }
    if !stats.top_tags.is_empty() {
        println!("Top tags:");
        for (tag, count) in &stats.top_tags {
            println!("  {tag}: {count}");
        }
    }
    Ok(())
}
