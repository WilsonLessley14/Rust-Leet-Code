use thiserror::Error;

use crate::core::types::Config;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid TOML: {0}")]
    InvalidToml(#[from] toml::de::Error),
}

/// Parse a config file body. An empty string produces the default config.
pub fn parse_config(toml_str: &str) -> Result<Config, ConfigError> {
    if toml_str.trim().is_empty() {
        return Ok(Config::default());
    }
    Ok(toml::from_str(toml_str)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::HarnessConfig;

    #[test]
    fn empty_string_yields_default() {
        let cfg = parse_config("").unwrap();
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn whitespace_only_yields_default() {
        let cfg = parse_config("   \n\t  \n").unwrap();
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn parses_claude_code_harness() {
        let toml = r#"
            [harness]
            type = "claude-code"
            command = "claude-alt"
            permission_mode = "acceptEdits"
        "#;
        let cfg = parse_config(toml).unwrap();
        match cfg.harness {
            HarnessConfig::ClaudeCode(c) => {
                assert_eq!(c.command, "claude-alt");
                assert_eq!(c.permission_mode, "acceptEdits");
            }
            other => panic!("expected claude-code harness, got {other:?}"),
        }
    }

    #[test]
    fn claude_code_harness_defaults_fields() {
        let toml = r#"
            [harness]
            type = "claude-code"
        "#;
        let cfg = parse_config(toml).unwrap();
        match cfg.harness {
            HarnessConfig::ClaudeCode(c) => {
                assert_eq!(c.command, "claude");
                assert_eq!(c.permission_mode, "bypassPermissions");
            }
            _ => panic!("expected claude-code harness"),
        }
    }

    #[test]
    fn parses_local_llm_harness() {
        let toml = r#"
            [harness]
            type = "local-llm"
            endpoint = "http://localhost:11434"
            model = "deepseek-coder"
        "#;
        let cfg = parse_config(toml).unwrap();
        match cfg.harness {
            HarnessConfig::LocalLlm(c) => {
                assert_eq!(c.endpoint, "http://localhost:11434");
                assert_eq!(c.model, "deepseek-coder");
            }
            _ => panic!("expected local-llm harness"),
        }
    }

    #[test]
    fn parses_anthropic_api_harness_with_model() {
        let toml = r#"
            [harness]
            type = "anthropic-api"
            model = "claude-sonnet-4-6"
        "#;
        let cfg = parse_config(toml).unwrap();
        match cfg.harness {
            HarnessConfig::AnthropicApi(c) => assert_eq!(c.model, "claude-sonnet-4-6"),
            _ => panic!("expected anthropic-api harness"),
        }
    }

    #[test]
    fn rejects_invalid_toml() {
        match parse_config("not = valid = toml") {
            Err(ConfigError::InvalidToml(_)) => {}
            other => panic!("expected InvalidToml, got {other:?}"),
        }
    }

    #[test]
    fn rejects_unknown_harness_type() {
        let toml = r#"
            [harness]
            type = "mystery"
        "#;
        assert!(parse_config(toml).is_err());
    }
}
