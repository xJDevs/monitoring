//! The coding agents whose sessions are grouped by project: Claude Code and Codex.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Agent {
    ClaudeCode,
    Codex,
}

impl Agent {
    /// The agent a process is a session of, from its name: `claude` is Claude Code.
    pub fn from_process_name(name: &str) -> Option<Self> {
        match name {
            "claude" | "claude.exe" => Some(Self::ClaudeCode),
            "codex" => Some(Self::Codex),
            _ => None,
        }
    }

    /// The agent calling the MCP server, from the name its client gives: `claude-code`, `codex-…`.
    pub fn from_client_name(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        if name.contains("claude") {
            Some(Self::ClaudeCode)
        } else if name.contains("codex") {
            Some(Self::Codex)
        } else {
            None
        }
    }

    /// How it is named in a sentence: «Claude cerró Slack».
    pub fn short_label(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude",
            Self::Codex => "Codex",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    /// How a closed session is picked up again.
    pub fn resume_command(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude --resume",
            Self::Codex => "codex resume",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_agents_by_process_name() {
        assert_eq!(Agent::from_process_name("claude"), Some(Agent::ClaudeCode));
        assert_eq!(
            Agent::from_process_name("claude.exe"),
            Some(Agent::ClaudeCode)
        );
        assert_eq!(Agent::from_process_name("codex"), Some(Agent::Codex));
        assert_eq!(Agent::from_process_name("Claude"), None);
    }

    #[test]
    fn knows_the_agents_by_client_name() {
        assert_eq!(
            Agent::from_client_name("claude-code"),
            Some(Agent::ClaudeCode)
        );
        assert_eq!(
            Agent::from_client_name("codex-mcp-client"),
            Some(Agent::Codex)
        );
        assert_eq!(Agent::from_client_name("inspector"), None);
    }
}
