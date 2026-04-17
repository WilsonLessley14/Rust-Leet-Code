use thiserror::Error;

use crate::core::types::HarnessConfig;

pub mod claude_code;

#[derive(Debug, Error)]
pub enum HarnessError {
    #[error("harness binary not found: {0}")]
    Unavailable(String),
    #[error("harness execution failed: {0}")]
    ExecutionFailed(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("harness exited with status {status}: {stderr}")]
    NonZeroExit { status: i32, stderr: String },
    #[error("harness `{0}` is not implemented yet")]
    NotImplemented(&'static str),
}

/// Sends a single review request to an agent runner and returns the
/// markdown review it produces. Implementations are responsible for
/// whatever transport / process management the runner requires.
pub trait AgentHarness {
    fn review(&self, prompt: &str) -> Result<String, HarnessError>;
}

pub fn harness_for(cfg: &HarnessConfig) -> Box<dyn AgentHarness> {
    match cfg {
        HarnessConfig::ClaudeCode(c) => {
            Box::new(claude_code::ClaudeCodeHarness::new(c.clone()))
        }
        HarnessConfig::OpenCode(_) => Box::new(NotImplementedHarness("open-code")),
        HarnessConfig::LocalLlm(_) => Box::new(NotImplementedHarness("local-llm")),
        HarnessConfig::AnthropicApi(_) => Box::new(NotImplementedHarness("anthropic-api")),
    }
}

pub struct NotImplementedHarness(pub &'static str);

impl AgentHarness for NotImplementedHarness {
    fn review(&self, _prompt: &str) -> Result<String, HarnessError> {
        Err(HarnessError::NotImplemented(self.0))
    }
}
