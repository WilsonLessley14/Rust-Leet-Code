use anyhow::{Context, Result};

const LEETCODE_GRAPHQL: &str = "https://leetcode.com/graphql/";

const DAILY_QUERY: &str = r#"
query questionOfToday {
    activeDailyCodingChallengeQuestion {
        date
        link
        question {
            questionFrontendId
            titleSlug
            title
            difficulty
            content
            topicTags { name slug }
            codeSnippets { langSlug code }
            exampleTestcases
        }
    }
}
"#;

pub fn fetch_daily_problem_json() -> Result<String> {
    let body = serde_json::json!({
        "query": DAILY_QUERY,
        "operationName": "questionOfToday",
    });

    let response = ureq::post(LEETCODE_GRAPHQL)
        .set("Content-Type", "application/json")
        .set("User-Agent", "rlc/0.1 (daily leetcode helper)")
        .send_json(body)
        .context("failed to contact LeetCode GraphQL")?;

    response
        .into_string()
        .context("failed to read LeetCode response body")
}
