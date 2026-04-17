use std::process::{Command, Stdio};

use super::{AgentHarness, HarnessError};
use crate::core::types::ClaudeCodeConfig;

pub struct ClaudeCodeHarness {
    cfg: ClaudeCodeConfig,
}

impl ClaudeCodeHarness {
    pub fn new(cfg: ClaudeCodeConfig) -> Self {
        Self { cfg }
    }
}

impl AgentHarness for ClaudeCodeHarness {
    fn review(&self, prompt: &str) -> Result<String, HarnessError> {
        let output = Command::new(&self.cfg.command)
            .arg("-p")
            .arg("--permission-mode")
            .arg(&self.cfg.permission_mode)
            .arg(prompt)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    HarnessError::Unavailable(format!(
                        "command `{}` not found in PATH",
                        self.cfg.command
                    ))
                } else {
                    HarnessError::Io(e)
                }
            })?;

        if !output.status.success() {
            return Err(HarnessError::NonZeroExit {
                status: output.status.code().unwrap_or(-1),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            });
        }

        String::from_utf8(output.stdout)
            .map_err(|e| HarnessError::ExecutionFailed(format!("stdout was not UTF-8: {e}")))
    }
}
