use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopicTag {
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub frontend_id: String,
    pub title: String,
    pub title_slug: String,
    pub difficulty: Difficulty,
    pub content_html: String,
    pub topic_tags: Vec<TopicTag>,
    pub example_testcases: String,
    pub rust_snippet: Option<String>,
    pub link: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentProblem {
    pub slug: String,
    pub dir_name: String,
    pub date: String,
    pub started_at: String,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub problems_solved: u64,
    #[serde(default)]
    pub easy_solved: u64,
    #[serde(default)]
    pub medium_solved: u64,
    #[serde(default)]
    pub hard_solved: u64,
    #[serde(default)]
    pub tag_counts: BTreeMap<String, u64>,
    #[serde(default)]
    pub last_solved_date: Option<String>,
    #[serde(default)]
    pub current: Option<CurrentProblem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub date: String,
    pub slug: String,
    pub title: String,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
    pub started_at: String,
    pub completed_at: String,
    pub duration_minutes: u64,
    pub lines_of_code: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub total: u64,
    pub easy: u64,
    pub medium: u64,
    pub hard: u64,
    pub current_streak: u64,
    pub avg_minutes_easy: Option<f64>,
    pub avg_minutes_medium: Option<f64>,
    pub avg_minutes_hard: Option<f64>,
    pub top_tags: Vec<(String, u64)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum HarnessConfig {
    ClaudeCode(ClaudeCodeConfig),
    OpenCode(OpenCodeConfig),
    LocalLlm(LocalLlmConfig),
    AnthropicApi(AnthropicApiConfig),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeCodeConfig {
    #[serde(default = "default_claude_cmd")]
    pub command: String,
    #[serde(default = "default_permission_mode")]
    pub permission_mode: String,
}

fn default_claude_cmd() -> String {
    "claude".to_string()
}

fn default_permission_mode() -> String {
    "bypassPermissions".to_string()
}

impl Default for ClaudeCodeConfig {
    fn default() -> Self {
        Self {
            command: default_claude_cmd(),
            permission_mode: default_permission_mode(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenCodeConfig {
    #[serde(default)]
    pub command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalLlmConfig {
    pub endpoint: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnthropicApiConfig {
    #[serde(default = "default_anthropic_model")]
    pub model: String,
}

fn default_anthropic_model() -> String {
    "claude-opus-4-7".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub harness: HarnessConfig,
}

impl Default for HarnessConfig {
    fn default() -> Self {
        HarnessConfig::ClaudeCode(ClaudeCodeConfig::default())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            harness: HarnessConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub path: PathBuf,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLayout {
    pub dir_name: String,
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewContext {
    pub problem_title: String,
    pub problem_difficulty: Difficulty,
    pub problem_readme: String,
    pub solution_source: String,
    pub profile_json: String,
    pub tags: Vec<String>,
    pub recent_takeaways: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Takeaway {
    pub tag: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewTakeaways {
    pub date: String,
    pub slug: String,
    pub takeaways: Vec<Takeaway>,
}
