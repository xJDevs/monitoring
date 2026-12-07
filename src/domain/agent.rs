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
}
