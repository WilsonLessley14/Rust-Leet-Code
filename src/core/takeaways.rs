use std::collections::BTreeMap;

use thiserror::Error;

use crate::core::types::{ReviewTakeaways, Takeaway};

#[derive(Debug, Error)]
pub enum TakeawayError {
    #[error("invalid takeaway log entry on line {line}: {source}")]
    InvalidEntry {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Extract structured takeaways from a review markdown document.
///
/// Expects a section starting with `## Takeaways` (case-insensitive) where
/// each takeaway is a bullet of the form:
///
/// ```text
/// - `tag/path` free-form note
/// ```
///
/// Bullets that don't match this shape are silently skipped. Any other `##`
/// heading ends the section.
pub fn parse_takeaways(review_md: &str) -> Vec<Takeaway> {
    let mut out = Vec::new();
    let mut in_section = false;

    for line in review_md.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("## ") {
            in_section = rest.trim().eq_ignore_ascii_case("takeaways");
            continue;
        }
        if trimmed.starts_with('#') {
            in_section = false;
            continue;
        }
        if !in_section {
            continue;
        }

        let without_bullet = match trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            Some(s) => s.trim_start(),
            None => continue,
        };

        let rest = match without_bullet.strip_prefix('`') {
            Some(r) => r,
            None => continue,
        };
        let close = match rest.find('`') {
            Some(i) => i,
            None => continue,
        };

        let tag = rest[..close].trim().to_string();
        let note = rest[close + 1..].trim().to_string();
        if tag.is_empty() || note.is_empty() {
            continue;
        }
        out.push(Takeaway { tag, note });
    }

    out
}

pub fn format_takeaway_log_line(set: &ReviewTakeaways) -> Result<String, TakeawayError> {
    Ok(serde_json::to_string(set)?)
}

pub fn parse_takeaway_log(jsonl: &str) -> Result<Vec<ReviewTakeaways>, TakeawayError> {
    let mut out = Vec::new();
    for (idx, line) in jsonl.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<ReviewTakeaways>(line) {
            Ok(set) => out.push(set),
            Err(source) => {
                return Err(TakeawayError::InvalidEntry {
                    line: idx + 1,
                    source,
                })
            }
        }
    }
    Ok(out)
}

/// Render the last `limit` review sets as a grouped-by-tag summary suitable
/// for pasting into the review prompt. Tags are sorted by frequency
/// descending, ties broken by tag name. For each tag the most recent note is
/// shown (determined by scanning newest-first through the supplied sets).
pub fn render_recent_takeaways(sets: &[ReviewTakeaways], limit: usize) -> String {
    let recent: Vec<&ReviewTakeaways> = sets.iter().rev().take(limit).collect();
    if recent.is_empty() || recent.iter().all(|s| s.takeaways.is_empty()) {
        return "_No prior takeaways yet. This is an early review — be kind._".to_string();
    }

    // tag -> (count, most_recent_note, most_recent_date)
    let mut groups: BTreeMap<String, (u64, String, String)> = BTreeMap::new();
    for set in &recent {
        for tk in &set.takeaways {
            let entry = groups.entry(tk.tag.clone()).or_insert_with(|| {
                (0, tk.note.clone(), set.date.clone())
            });
            entry.0 += 1;
        }
    }

    let mut vec: Vec<(String, (u64, String, String))> = groups.into_iter().collect();
    vec.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| a.0.cmp(&b.0)));

    let mut out = String::new();
    for (tag, (count, note, date)) in vec {
        out.push_str(&format!(
            "- `{tag}` (×{count}) — most recent ({date}): {note}\n"
        ));
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_simple_takeaways() {
        let md = "## Summary\nfoo\n\n## Takeaways\n\n- `rust/iterators` prefer fold over mutable accumulator\n- `algo/two-pointer` two pointers pair with sorting\n";
        let ts = parse_takeaways(md);
        assert_eq!(ts.len(), 2);
        assert_eq!(ts[0].tag, "rust/iterators");
        assert_eq!(ts[0].note, "prefer fold over mutable accumulator");
        assert_eq!(ts[1].tag, "algo/two-pointer");
    }

    #[test]
    fn other_sections_do_not_leak_in() {
        let md = "## Summary\n- `should/ignore` not a takeaway\n\n## Takeaways\n- `rust/x` note\n";
        let ts = parse_takeaways(md);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].tag, "rust/x");
    }

    #[test]
    fn heading_after_takeaways_ends_section() {
        let md = "## Takeaways\n- `a/b` one\n## Next\n- `ignored` because outside\n";
        let ts = parse_takeaways(md);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].tag, "a/b");
    }

    #[test]
    fn handles_star_bullets() {
        let md = "## Takeaways\n* `rust/a` star bullet\n";
        let ts = parse_takeaways(md);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].tag, "rust/a");
    }

    #[test]
    fn empty_or_malformed_bullets_skipped() {
        let md = "## Takeaways\n- not a tag bullet\n- `` empty tag\n- `tag-only`\n- `tag` note here\n";
        let ts = parse_takeaways(md);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].tag, "tag");
        assert_eq!(ts[0].note, "note here");
    }

    #[test]
    fn missing_section_yields_empty() {
        let md = "## Summary\nnothing to see\n";
        assert!(parse_takeaways(md).is_empty());
    }

    #[test]
    fn case_insensitive_heading_match() {
        let md = "## takeaways\n- `rust/x` note\n";
        assert_eq!(parse_takeaways(md).len(), 1);
    }

    #[test]
    fn roundtrip_log_entry() {
        let set = ReviewTakeaways {
            date: "2026-04-17".into(),
            slug: "two-sum".into(),
            takeaways: vec![Takeaway {
                tag: "rust/iterators".into(),
                note: "prefer fold".into(),
            }],
        };
        let line = format_takeaway_log_line(&set).unwrap();
        let parsed = parse_takeaway_log(&line).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], set);
    }

    #[test]
    fn log_skips_blank_lines() {
        let set = ReviewTakeaways {
            date: "2026-04-17".into(),
            slug: "s".into(),
            takeaways: vec![],
        };
        let line = format_takeaway_log_line(&set).unwrap();
        let blob = format!("\n\n{line}\n\n");
        assert_eq!(parse_takeaway_log(&blob).unwrap().len(), 1);
    }

    #[test]
    fn log_reports_bad_line_number() {
        let good = format_takeaway_log_line(&ReviewTakeaways {
            date: "2026-04-17".into(),
            slug: "s".into(),
            takeaways: vec![],
        })
        .unwrap();
        let blob = format!("{good}\ngarbage-not-json\n{good}");
        match parse_takeaway_log(&blob) {
            Err(TakeawayError::InvalidEntry { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected InvalidEntry on line 2, got {other:?}"),
        }
    }

    fn set(date: &str, slug: &str, tags: &[(&str, &str)]) -> ReviewTakeaways {
        ReviewTakeaways {
            date: date.into(),
            slug: slug.into(),
            takeaways: tags
                .iter()
                .map(|(t, n)| Takeaway {
                    tag: (*t).into(),
                    note: (*n).into(),
                })
                .collect(),
        }
    }

    #[test]
    fn recent_render_empty_has_encouraging_message() {
        let out = render_recent_takeaways(&[], 10);
        assert!(out.contains("No prior takeaways"));
    }

    #[test]
    fn recent_render_groups_by_tag_and_counts() {
        let sets = vec![
            set("2026-04-15", "a", &[("rust/iterators", "old note")]),
            set(
                "2026-04-16",
                "b",
                &[("rust/iterators", "mid note"), ("algo/dp", "new pattern")],
            ),
            set(
                "2026-04-17",
                "c",
                &[("rust/iterators", "newest note"), ("algo/dp", "another dp")],
            ),
        ];
        let out = render_recent_takeaways(&sets, 10);
        assert!(out.contains("`rust/iterators` (×3)"));
        assert!(out.contains("`algo/dp` (×2)"));
        // Most recent note per tag wins (from 2026-04-17, since we go newest-first).
        assert!(out.contains("newest note"));
        assert!(out.contains("another dp"));
    }

    #[test]
    fn recent_render_respects_limit() {
        let sets = vec![
            set("2026-04-10", "a", &[("old/tag", "ancient")]),
            set("2026-04-15", "b", &[("recent/tag", "mid")]),
            set("2026-04-17", "c", &[("recent/tag", "latest")]),
        ];
        let out = render_recent_takeaways(&sets, 2);
        assert!(out.contains("recent/tag"));
        assert!(!out.contains("old/tag"));
    }

    #[test]
    fn recent_render_sorts_ties_by_tag_name() {
        let sets = vec![set(
            "2026-04-17",
            "a",
            &[("z/alpha", "z"), ("a/beta", "a"), ("m/mid", "m")],
        )];
        let out = render_recent_takeaways(&sets, 10);
        let a_pos = out.find("a/beta").unwrap();
        let m_pos = out.find("m/mid").unwrap();
        let z_pos = out.find("z/alpha").unwrap();
        assert!(a_pos < m_pos && m_pos < z_pos);
    }
}
