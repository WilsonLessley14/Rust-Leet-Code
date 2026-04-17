use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::core::types::{Difficulty, HistoryEntry, Stats};

/// Compute aggregate statistics across all completed problems.
///
/// Pure: `today` is supplied by the caller so the function does not read a
/// wall clock. Pass the date to treat as "today" for streak purposes.
pub fn compute_stats(entries: &[HistoryEntry], today: NaiveDate) -> Stats {
    let mut stats = Stats::default();
    stats.total = entries.len() as u64;

    let mut easy_minutes: Vec<u64> = Vec::new();
    let mut medium_minutes: Vec<u64> = Vec::new();
    let mut hard_minutes: Vec<u64> = Vec::new();
    let mut tag_counts: BTreeMap<String, u64> = BTreeMap::new();

    for entry in entries {
        match entry.difficulty {
            Difficulty::Easy => {
                stats.easy += 1;
                easy_minutes.push(entry.duration_minutes);
            }
            Difficulty::Medium => {
                stats.medium += 1;
                medium_minutes.push(entry.duration_minutes);
            }
            Difficulty::Hard => {
                stats.hard += 1;
                hard_minutes.push(entry.duration_minutes);
            }
        }
        for tag in &entry.tags {
            *tag_counts.entry(tag.clone()).or_insert(0) += 1;
        }
    }

    stats.avg_minutes_easy = mean(&easy_minutes);
    stats.avg_minutes_medium = mean(&medium_minutes);
    stats.avg_minutes_hard = mean(&hard_minutes);

    // Top 5 tags by frequency, stable order by tag name on ties (BTreeMap iteration).
    let mut tag_vec: Vec<(String, u64)> = tag_counts.into_iter().collect();
    tag_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    stats.top_tags = tag_vec.into_iter().take(5).collect();

    stats.current_streak = compute_streak(entries, today);

    stats
}

/// Current consecutive-day streak ending at or before `today`.
///
/// A streak is the longest run of consecutive dates (one entry per day counts)
/// that is anchored to `today` or `today - 1` (so finishing yesterday still
/// keeps your streak alive on today's fetch).
pub fn compute_streak(entries: &[HistoryEntry], today: NaiveDate) -> u64 {
    if entries.is_empty() {
        return 0;
    }
    let mut dates: Vec<NaiveDate> = entries
        .iter()
        .filter_map(|e| NaiveDate::parse_from_str(&e.date, "%Y-%m-%d").ok())
        .collect();
    dates.sort();
    dates.dedup();

    let Some(&last) = dates.last() else {
        return 0;
    };

    let gap = today.signed_duration_since(last).num_days();
    if gap > 1 || gap < 0 {
        return 0;
    }

    let mut streak = 1u64;
    let mut cursor = last;
    for &d in dates.iter().rev().skip(1) {
        if cursor.signed_duration_since(d).num_days() == 1 {
            streak += 1;
            cursor = d;
        } else {
            break;
        }
    }
    streak
}

fn mean(values: &[u64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        let sum: u64 = values.iter().sum();
        Some(sum as f64 / values.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(date: &str, diff: Difficulty, minutes: u64, tags: &[&str]) -> HistoryEntry {
        HistoryEntry {
            date: date.into(),
            slug: format!("slug-{date}"),
            title: "T".into(),
            difficulty: diff,
            tags: tags.iter().map(|s| s.to_string()).collect(),
            started_at: "2026-04-17T08:00:00Z".into(),
            completed_at: "2026-04-17T08:30:00Z".into(),
            duration_minutes: minutes,
            lines_of_code: 10,
        }
    }

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn empty_entries_yield_default_stats() {
        let s = compute_stats(&[], date("2026-04-17"));
        assert_eq!(s.total, 0);
        assert_eq!(s.current_streak, 0);
        assert!(s.top_tags.is_empty());
        assert_eq!(s.avg_minutes_easy, None);
    }

    #[test]
    fn counts_by_difficulty() {
        let entries = vec![
            entry("2026-04-15", Difficulty::Easy, 20, &[]),
            entry("2026-04-16", Difficulty::Medium, 40, &[]),
            entry("2026-04-17", Difficulty::Hard, 60, &[]),
        ];
        let s = compute_stats(&entries, date("2026-04-17"));
        assert_eq!(s.easy, 1);
        assert_eq!(s.medium, 1);
        assert_eq!(s.hard, 1);
        assert_eq!(s.total, 3);
    }

    #[test]
    fn averages_per_difficulty() {
        let entries = vec![
            entry("2026-04-15", Difficulty::Easy, 20, &[]),
            entry("2026-04-16", Difficulty::Easy, 40, &[]),
            entry("2026-04-17", Difficulty::Hard, 90, &[]),
        ];
        let s = compute_stats(&entries, date("2026-04-17"));
        assert_eq!(s.avg_minutes_easy, Some(30.0));
        assert_eq!(s.avg_minutes_medium, None);
        assert_eq!(s.avg_minutes_hard, Some(90.0));
    }

    #[test]
    fn top_tags_sorted_by_count_then_name() {
        let entries = vec![
            entry("2026-04-15", Difficulty::Easy, 10, &["array", "dp"]),
            entry("2026-04-16", Difficulty::Easy, 10, &["array"]),
            entry("2026-04-17", Difficulty::Easy, 10, &["dp", "graph"]),
        ];
        let s = compute_stats(&entries, date("2026-04-17"));
        assert_eq!(s.top_tags[0], ("array".to_string(), 2));
        assert_eq!(s.top_tags[1], ("dp".to_string(), 2));
        assert_eq!(s.top_tags[2], ("graph".to_string(), 1));
    }

    #[test]
    fn streak_is_consecutive_days_anchored_to_today() {
        let entries = vec![
            entry("2026-04-15", Difficulty::Easy, 10, &[]),
            entry("2026-04-16", Difficulty::Easy, 10, &[]),
            entry("2026-04-17", Difficulty::Easy, 10, &[]),
        ];
        assert_eq!(compute_streak(&entries, date("2026-04-17")), 3);
    }

    #[test]
    fn streak_allows_yesterday_anchor() {
        let entries = vec![
            entry("2026-04-15", Difficulty::Easy, 10, &[]),
            entry("2026-04-16", Difficulty::Easy, 10, &[]),
        ];
        assert_eq!(compute_streak(&entries, date("2026-04-17")), 2);
    }

    #[test]
    fn streak_breaks_on_gap() {
        let entries = vec![
            entry("2026-04-10", Difficulty::Easy, 10, &[]),
            entry("2026-04-16", Difficulty::Easy, 10, &[]),
            entry("2026-04-17", Difficulty::Easy, 10, &[]),
        ];
        assert_eq!(compute_streak(&entries, date("2026-04-17")), 2);
    }

    #[test]
    fn streak_zero_when_last_entry_too_old() {
        let entries = vec![entry("2026-04-10", Difficulty::Easy, 10, &[])];
        assert_eq!(compute_streak(&entries, date("2026-04-17")), 0);
    }

    #[test]
    fn streak_handles_duplicate_dates() {
        let entries = vec![
            entry("2026-04-17", Difficulty::Easy, 10, &[]),
            entry("2026-04-17", Difficulty::Easy, 10, &[]),
        ];
        assert_eq!(compute_streak(&entries, date("2026-04-17")), 1);
    }
}
