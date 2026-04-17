use serde::Deserialize;
use thiserror::Error;

use crate::core::types::{Difficulty, Problem, TopicTag};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("invalid JSON: {0}")]
    InvalidJson(#[from] serde_json::Error),
    #[error("GraphQL response contained no daily question")]
    MissingDaily,
    #[error("unknown difficulty: {0}")]
    UnknownDifficulty(String),
}

/// Parse the GraphQL response body into a `Problem` plus the challenge date string.
///
/// Expected response shape matches the `activeDailyCodingChallengeQuestion` query.
pub fn parse_daily_response(json: &str) -> Result<(Problem, String), ParseError> {
    let raw: RawResponse = serde_json::from_str(json)?;
    let daily = raw
        .data
        .active_daily_coding_challenge_question
        .ok_or(ParseError::MissingDaily)?;

    let difficulty = parse_difficulty(&daily.question.difficulty)?;

    let rust_snippet = daily
        .question
        .code_snippets
        .iter()
        .find(|s| s.lang_slug == "rust")
        .map(|s| s.code.clone());

    let topic_tags = daily
        .question
        .topic_tags
        .into_iter()
        .map(|t| TopicTag {
            name: t.name,
            slug: t.slug,
        })
        .collect();

    let problem = Problem {
        frontend_id: daily.question.question_frontend_id,
        title: daily.question.title,
        title_slug: daily.question.title_slug,
        difficulty,
        content_html: daily.question.content,
        topic_tags,
        example_testcases: daily.question.example_testcases,
        rust_snippet,
        link: format!("https://leetcode.com{}", daily.link),
    };

    Ok((problem, daily.date))
}

fn parse_difficulty(s: &str) -> Result<Difficulty, ParseError> {
    match s {
        "Easy" => Ok(Difficulty::Easy),
        "Medium" => Ok(Difficulty::Medium),
        "Hard" => Ok(Difficulty::Hard),
        other => Err(ParseError::UnknownDifficulty(other.to_string())),
    }
}

#[derive(Deserialize)]
struct RawResponse {
    data: RawData,
}

#[derive(Deserialize)]
struct RawData {
    #[serde(rename = "activeDailyCodingChallengeQuestion")]
    active_daily_coding_challenge_question: Option<RawDaily>,
}

#[derive(Deserialize)]
struct RawDaily {
    date: String,
    link: String,
    question: RawQuestion,
}

#[derive(Deserialize)]
struct RawQuestion {
    #[serde(rename = "questionFrontendId")]
    question_frontend_id: String,
    #[serde(rename = "titleSlug")]
    title_slug: String,
    title: String,
    difficulty: String,
    content: String,
    #[serde(rename = "topicTags")]
    topic_tags: Vec<RawTag>,
    #[serde(rename = "codeSnippets")]
    code_snippets: Vec<RawSnippet>,
    #[serde(rename = "exampleTestcases")]
    example_testcases: String,
}

#[derive(Deserialize)]
struct RawTag {
    name: String,
    slug: String,
}

#[derive(Deserialize)]
struct RawSnippet {
    #[serde(rename = "langSlug")]
    lang_slug: String,
    code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
        "data": {
            "activeDailyCodingChallengeQuestion": {
                "date": "2026-04-17",
                "link": "/problems/two-sum/",
                "question": {
                    "questionFrontendId": "1",
                    "titleSlug": "two-sum",
                    "title": "Two Sum",
                    "difficulty": "Easy",
                    "content": "<p>Given an array of integers <code>nums</code>...</p>",
                    "topicTags": [
                        {"name": "Array", "slug": "array"},
                        {"name": "Hash Table", "slug": "hash-table"}
                    ],
                    "codeSnippets": [
                        {"langSlug": "rust", "code": "impl Solution { pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> { vec![] } }"},
                        {"langSlug": "python3", "code": "class Solution:\n    pass"}
                    ],
                    "exampleTestcases": "[2,7,11,15]\n9\n[3,2,4]\n6"
                }
            }
        }
    }"#;

    #[test]
    fn parses_a_well_formed_response() {
        let (problem, date) = parse_daily_response(FIXTURE).expect("should parse");
        assert_eq!(date, "2026-04-17");
        assert_eq!(problem.frontend_id, "1");
        assert_eq!(problem.title, "Two Sum");
        assert_eq!(problem.title_slug, "two-sum");
        assert_eq!(problem.difficulty, Difficulty::Easy);
        assert_eq!(problem.topic_tags.len(), 2);
        assert_eq!(problem.topic_tags[0].slug, "array");
        assert_eq!(problem.topic_tags[1].slug, "hash-table");
        assert!(problem.content_html.contains("Given an array"));
        assert_eq!(problem.example_testcases, "[2,7,11,15]\n9\n[3,2,4]\n6");
        assert_eq!(problem.link, "https://leetcode.com/problems/two-sum/");
    }

    #[test]
    fn extracts_rust_snippet_when_present() {
        let (problem, _) = parse_daily_response(FIXTURE).unwrap();
        let snippet = problem.rust_snippet.expect("rust snippet should be present");
        assert!(snippet.contains("pub fn two_sum"));
    }

    #[test]
    fn returns_none_rust_snippet_when_leetcode_omits_rust() {
        let no_rust = FIXTURE.replace(
            r#"{"langSlug": "rust", "code": "impl Solution { pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> { vec![] } }"},"#,
            "",
        );
        let (problem, _) = parse_daily_response(&no_rust).unwrap();
        assert!(problem.rust_snippet.is_none());
    }

    #[test]
    fn errors_when_daily_question_is_null() {
        let json = r#"{"data":{"activeDailyCodingChallengeQuestion":null}}"#;
        match parse_daily_response(json) {
            Err(ParseError::MissingDaily) => {}
            other => panic!("expected MissingDaily, got {other:?}"),
        }
    }

    #[test]
    fn errors_on_malformed_json() {
        match parse_daily_response("not valid json at all") {
            Err(ParseError::InvalidJson(_)) => {}
            other => panic!("expected InvalidJson, got {other:?}"),
        }
    }

    #[test]
    fn errors_on_unknown_difficulty() {
        let bogus = FIXTURE.replace(r#""difficulty": "Easy""#, r#""difficulty": "Trivial""#);
        match parse_daily_response(&bogus) {
            Err(ParseError::UnknownDifficulty(s)) => assert_eq!(s, "Trivial"),
            other => panic!("expected UnknownDifficulty, got {other:?}"),
        }
    }

    #[test]
    fn handles_empty_topic_tags() {
        let no_tags = FIXTURE.replace(
            r#"[
                        {"name": "Array", "slug": "array"},
                        {"name": "Hash Table", "slug": "hash-table"}
                    ]"#,
            "[]",
        );
        let (problem, _) = parse_daily_response(&no_tags).unwrap();
        assert!(problem.topic_tags.is_empty());
    }
}
