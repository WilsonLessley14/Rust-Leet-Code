use thiserror::Error;

use crate::core::types::HistoryEntry;

#[derive(Debug, Error)]
pub enum HistoryError {
    #[error("invalid history entry on line {line}: {source}")]
    InvalidEntry {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Render a single history entry as one JSONL line (without a trailing newline).
pub fn format_jsonl_line(entry: &HistoryEntry) -> Result<String, HistoryError> {
    Ok(serde_json::to_string(entry)?)
}

/// Parse a JSONL blob into a list of entries. Blank lines are skipped.
pub fn parse_jsonl(jsonl: &str) -> Result<Vec<HistoryEntry>, HistoryError> {
    let mut out = Vec::new();
    for (idx, line) in jsonl.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<HistoryEntry>(line) {
            Ok(entry) => out.push(entry),
            Err(source) => {
                return Err(HistoryError::InvalidEntry {
                    line: idx + 1,
                    source,
                })
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::Difficulty;

    fn sample_entry() -> HistoryEntry {
        HistoryEntry {
            date: "2026-04-17".into(),
            slug: "two-sum".into(),
            title: "Two Sum".into(),
            difficulty: Difficulty::Easy,
            tags: vec!["array".into(), "hash-table".into()],
            started_at: "2026-04-17T08:00:00Z".into(),
            completed_at: "2026-04-17T08:30:00Z".into(),
            duration_minutes: 30,
            lines_of_code: 18,
        }
    }

    #[test]
    fn roundtrips_single_entry() {
        let entry = sample_entry();
        let line = format_jsonl_line(&entry).unwrap();
        let parsed = parse_jsonl(&line).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], entry);
    }

    #[test]
    fn roundtrips_multiple_entries() {
        let mut entry_a = sample_entry();
        entry_a.slug = "a".into();
        let mut entry_b = sample_entry();
        entry_b.slug = "b".into();
        entry_b.difficulty = Difficulty::Hard;

        let blob = format!(
            "{}\n{}",
            format_jsonl_line(&entry_a).unwrap(),
            format_jsonl_line(&entry_b).unwrap()
        );
        let parsed = parse_jsonl(&blob).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].slug, "a");
        assert_eq!(parsed[1].slug, "b");
        assert_eq!(parsed[1].difficulty, Difficulty::Hard);
    }

    #[test]
    fn skips_blank_lines() {
        let line = format_jsonl_line(&sample_entry()).unwrap();
        let blob = format!("\n\n{line}\n\n");
        let parsed = parse_jsonl(&blob).unwrap();
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn empty_input_yields_empty_vec() {
        let parsed = parse_jsonl("").unwrap();
        assert!(parsed.is_empty());
    }

    #[test]
    fn reports_line_number_on_parse_failure() {
        let good = format_jsonl_line(&sample_entry()).unwrap();
        let blob = format!("{good}\nnot-json-at-all\n{good}");
        match parse_jsonl(&blob) {
            Err(HistoryError::InvalidEntry { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected InvalidEntry on line 2, got {other:?}"),
        }
    }
}
