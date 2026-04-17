use crate::core::types::{Difficulty, ReviewContext};

/// The review prompt template, embedded at compile time.
pub const REVIEW_PROMPT_TEMPLATE: &str = include_str!("../../prompts/review.md");

/// Fill the review prompt template with context from the current problem.
/// Pure: does straightforward placeholder substitution.
///
/// Replacement order matters: we substitute the user-provided strings
/// (`profile_json`, `solution_source`, `recent_takeaways`) last so their
/// content cannot be re-processed by subsequent `.replace` calls. This makes
/// the rendering safe even if those strings happen to contain `{{...}}`
/// sequences of their own.
pub fn render_review_prompt(template: &str, ctx: &ReviewContext) -> String {
    template
        .replace("{{problem_title}}", &ctx.problem_title)
        .replace("{{problem_difficulty}}", difficulty_label(ctx.problem_difficulty))
        .replace("{{tags}}", &ctx.tags.join(", "))
        .replace("{{problem_readme}}", &ctx.problem_readme)
        .replace("{{solution_source}}", &ctx.solution_source)
        .replace("{{recent_takeaways}}", &ctx.recent_takeaways)
        .replace("{{profile_json}}", &ctx.profile_json)
}

fn difficulty_label(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "Easy",
        Difficulty::Medium => "Medium",
        Difficulty::Hard => "Hard",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_ctx() -> ReviewContext {
        ReviewContext {
            problem_title: "Two Sum".into(),
            problem_difficulty: Difficulty::Easy,
            problem_readme: "Find two numbers that sum to target.".into(),
            solution_source: "pub fn two_sum() {}".into(),
            profile_json: r#"{"problems_solved":3}"#.into(),
            tags: vec!["array".into(), "hash-table".into()],
            recent_takeaways: "- `rust/iterators` (×2) — most recent (2026-04-16): prefer fold"
                .into(),
        }
    }

    #[test]
    fn substitutes_all_placeholders() {
        let template = "T:{{problem_title}} D:{{problem_difficulty}} TG:{{tags}} R:{{problem_readme}} S:{{solution_source}} P:{{profile_json}} RT:{{recent_takeaways}}";
        let out = render_review_prompt(template, &sample_ctx());
        assert!(out.contains("T:Two Sum"));
        assert!(out.contains("D:Easy"));
        assert!(out.contains("TG:array, hash-table"));
        assert!(out.contains("R:Find two numbers that sum to target."));
        assert!(out.contains("S:pub fn two_sum() {}"));
        assert!(out.contains(r#"P:{"problems_solved":3}"#));
        assert!(out.contains("RT:- `rust/iterators` (×2)"));
    }

    #[test]
    fn leaves_unrelated_text_untouched() {
        let out = render_review_prompt("no placeholders here", &sample_ctx());
        assert_eq!(out, "no placeholders here");
    }

    #[test]
    fn embedded_template_has_all_placeholders() {
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{problem_title}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{problem_difficulty}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{tags}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{problem_readme}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{solution_source}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{profile_json}}"));
        assert!(REVIEW_PROMPT_TEMPLATE.contains("{{recent_takeaways}}"));
    }

    #[test]
    fn embedded_template_renders_end_to_end() {
        let out = render_review_prompt(REVIEW_PROMPT_TEMPLATE, &sample_ctx());
        assert!(out.contains("Two Sum"));
        assert!(out.contains("Easy"));
        assert!(out.contains("array, hash-table"));
        assert!(!out.contains("{{"));
    }

    #[test]
    fn difficulty_labels_are_capitalized() {
        assert_eq!(difficulty_label(Difficulty::Easy), "Easy");
        assert_eq!(difficulty_label(Difficulty::Medium), "Medium");
        assert_eq!(difficulty_label(Difficulty::Hard), "Hard");
    }
}
