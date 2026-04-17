use crate::core::types::{CurrentProblem, Difficulty, HistoryEntry, Problem, Profile};

/// Mark a freshly-fetched problem as the user's current in-progress problem.
/// Pure: returns a new `Profile` with `current` populated.
pub fn apply_fetch(
    mut profile: Profile,
    problem: &Problem,
    dir_name: String,
    date: String,
    started_at_rfc3339: String,
) -> Profile {
    profile.current = Some(CurrentProblem {
        slug: problem.title_slug.clone(),
        dir_name,
        date,
        started_at: started_at_rfc3339,
        difficulty: problem.difficulty,
        tags: problem.topic_tags.iter().map(|t| t.slug.clone()).collect(),
    });
    profile
}

/// Outcome of completing the current problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionOutcome {
    pub profile: Profile,
    pub entry: HistoryEntry,
}

/// Mark the current problem as complete. Returns the updated profile and the
/// history entry to append. Returns `None` when there is no current problem.
///
/// `duration_minutes` is computed by the caller from clock reads so this
/// function stays pure (no wall-clock dependency).
pub fn apply_complete(
    mut profile: Profile,
    title: String,
    completed_at_rfc3339: String,
    duration_minutes: u64,
    lines_of_code: u64,
) -> Option<CompletionOutcome> {
    let current = profile.current.take()?;
    let entry = HistoryEntry {
        date: current.date.clone(),
        slug: current.slug.clone(),
        title,
        difficulty: current.difficulty,
        tags: current.tags.clone(),
        started_at: current.started_at,
        completed_at: completed_at_rfc3339,
        duration_minutes,
        lines_of_code,
    };

    profile.problems_solved += 1;
    match current.difficulty {
        Difficulty::Easy => profile.easy_solved += 1,
        Difficulty::Medium => profile.medium_solved += 1,
        Difficulty::Hard => profile.hard_solved += 1,
    }
    for tag in &current.tags {
        *profile.tag_counts.entry(tag.clone()).or_insert(0) += 1;
    }
    profile.last_solved_date = Some(current.date);

    Some(CompletionOutcome { profile, entry })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::TopicTag;

    fn sample_problem() -> Problem {
        Problem {
            frontend_id: "1".into(),
            title: "Two Sum".into(),
            title_slug: "two-sum".into(),
            difficulty: Difficulty::Easy,
            content_html: String::new(),
            topic_tags: vec![
                TopicTag {
                    name: "Array".into(),
                    slug: "array".into(),
                },
                TopicTag {
                    name: "Hash Table".into(),
                    slug: "hash-table".into(),
                },
            ],
            example_testcases: String::new(),
            rust_snippet: None,
            link: "https://leetcode.com/problems/two-sum/".into(),
        }
    }

    #[test]
    fn fetch_sets_current_with_tags() {
        let profile = Profile::default();
        let problem = sample_problem();
        let updated = apply_fetch(
            profile,
            &problem,
            "2026-04-17-two-sum".into(),
            "2026-04-17".into(),
            "2026-04-17T08:00:00Z".into(),
        );
        let current = updated.current.expect("current should be set");
        assert_eq!(current.slug, "two-sum");
        assert_eq!(current.dir_name, "2026-04-17-two-sum");
        assert_eq!(current.date, "2026-04-17");
        assert_eq!(current.difficulty, Difficulty::Easy);
        assert_eq!(current.tags, vec!["array", "hash-table"]);
    }

    #[test]
    fn fetch_overwrites_previous_current() {
        let mut profile = Profile::default();
        profile.current = Some(CurrentProblem {
            slug: "old".into(),
            dir_name: "old-dir".into(),
            date: "2026-01-01".into(),
            started_at: "2026-01-01T00:00:00Z".into(),
            difficulty: Difficulty::Hard,
            tags: vec!["graph".into()],
        });
        let problem = sample_problem();
        let updated = apply_fetch(
            profile,
            &problem,
            "2026-04-17-two-sum".into(),
            "2026-04-17".into(),
            "2026-04-17T08:00:00Z".into(),
        );
        let current = updated.current.unwrap();
        assert_eq!(current.slug, "two-sum");
    }

    #[test]
    fn complete_returns_none_when_no_current() {
        let profile = Profile::default();
        let out = apply_complete(
            profile,
            "Anything".into(),
            "2026-04-17T09:00:00Z".into(),
            30,
            12,
        );
        assert!(out.is_none());
    }

    #[test]
    fn complete_clears_current_and_increments_counters() {
        let profile = apply_fetch(
            Profile::default(),
            &sample_problem(),
            "2026-04-17-two-sum".into(),
            "2026-04-17".into(),
            "2026-04-17T08:00:00Z".into(),
        );
        let CompletionOutcome { profile, entry } = apply_complete(
            profile,
            "Two Sum".into(),
            "2026-04-17T08:30:00Z".into(),
            30,
            18,
        )
        .expect("should complete");

        assert!(profile.current.is_none());
        assert_eq!(profile.problems_solved, 1);
        assert_eq!(profile.easy_solved, 1);
        assert_eq!(profile.medium_solved, 0);
        assert_eq!(profile.hard_solved, 0);
        assert_eq!(profile.tag_counts.get("array"), Some(&1));
        assert_eq!(profile.tag_counts.get("hash-table"), Some(&1));
        assert_eq!(profile.last_solved_date.as_deref(), Some("2026-04-17"));

        assert_eq!(entry.slug, "two-sum");
        assert_eq!(entry.title, "Two Sum");
        assert_eq!(entry.difficulty, Difficulty::Easy);
        assert_eq!(entry.tags, vec!["array", "hash-table"]);
        assert_eq!(entry.duration_minutes, 30);
        assert_eq!(entry.lines_of_code, 18);
    }

    #[test]
    fn complete_accumulates_tag_counts_across_problems() {
        let mut problem_a = sample_problem();
        problem_a.title_slug = "a".into();
        let mut problem_b = sample_problem();
        problem_b.title_slug = "b".into();
        problem_b.difficulty = Difficulty::Medium;

        let profile = apply_fetch(
            Profile::default(),
            &problem_a,
            "2026-04-17-a".into(),
            "2026-04-17".into(),
            "2026-04-17T08:00:00Z".into(),
        );
        let CompletionOutcome { profile, .. } = apply_complete(
            profile,
            "A".into(),
            "2026-04-17T08:30:00Z".into(),
            30,
            10,
        )
        .unwrap();

        let profile = apply_fetch(
            profile,
            &problem_b,
            "2026-04-18-b".into(),
            "2026-04-18".into(),
            "2026-04-18T08:00:00Z".into(),
        );
        let CompletionOutcome { profile, .. } = apply_complete(
            profile,
            "B".into(),
            "2026-04-18T09:00:00Z".into(),
            60,
            25,
        )
        .unwrap();

        assert_eq!(profile.problems_solved, 2);
        assert_eq!(profile.easy_solved, 1);
        assert_eq!(profile.medium_solved, 1);
        assert_eq!(profile.tag_counts.get("array"), Some(&2));
        assert_eq!(profile.tag_counts.get("hash-table"), Some(&2));
    }
}
