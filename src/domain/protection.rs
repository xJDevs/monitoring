//! What is never closed (spec D), and why, in words: all of «Sistema», what macOS needs, monitoring
//! itself, the terminal it was opened from and the agent session that is calling it.

use std::collections::{HashMap, HashSet};

use super::app_group::{AppGroup, AppKind, ProcessSample};

/// The window and the MCP server are each other's monitoring: neither closes the other.
const MONITORING_NAME: &str = "monitoring";

/// The processes macOS needs even when they show up outside «Sistema».
const ALWAYS_PROTECTED: [&str; 4] = ["Finder", "Dock", "WindowServer", "loginwindow"];

/// The processes of this moment that keep monitoring alive.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Guard {
    pub monitoring_pid: u32,
    /// The terminal monitoring was opened from, if any.
    pub terminal_pid: Option<u32>,
    /// The agent session calling the MCP server, if any.
    pub caller_session_pid: Option<u32>,
}

/// How far up the chain to look for the terminal: real chains are short; this only stops a loop.
const MAX_CHAIN_LENGTH: usize = 64;

impl Guard {
    /// The guard of the window: monitoring itself, and the app it was opened from (a terminal, or
    /// the app an agent session runs in), the first app up its chain of parents. Opened from the
    /// Dock or Spotlight its parent is `launchd`, and there is none.
    pub fn for_window(apps: &[AppGroup], monitoring_pid: u32) -> Self {
        let processes = || apps.iter().flat_map(|app| app.processes.iter());
        let parents: HashMap<u32, u32> = processes()
            .filter_map(|process| Some((process.pid, process.parent_pid?)))
            .collect();
        let app_pids: HashSet<u32> = apps
            .iter()
            .filter(|app| matches!(app.kind, AppKind::Bundle { .. }))
            .flat_map(|app| app.processes.iter().map(|process| process.pid))
            .collect();
        let mut current = monitoring_pid;
        let mut terminal_pid = None;
        for _ in 0..MAX_CHAIN_LENGTH {
            match parents.get(&current) {
                Some(parent) if app_pids.contains(parent) => {
                    terminal_pid = Some(*parent);
                    break;
                }
                Some(parent) if *parent != current => current = *parent,
                _ => break,
            }
        }
        Self {
            monitoring_pid,
            terminal_pid,
            caller_session_pid: None,
        }
    }

    /// The guard of the MCP server: the same, plus the agent session that launched it (its parent),
    /// with everything that session launched.
    pub fn for_agent(apps: &[AppGroup], monitoring_pid: u32, caller_pid: u32) -> Self {
        Self {
            caller_session_pid: Some(caller_pid),
            ..Self::for_window(apps, monitoring_pid)
        }
    }
}

/// `None` when the row can be closed; otherwise why not, to show after «No se puede: ».
pub fn why_protected(app: &AppGroup, guard: &Guard) -> Option<String> {
    if app.kind == AppKind::System {
        return Some("es parte de macOS y la Mac lo necesita para funcionar.".to_string());
    }
    if !app.is_measured() {
        return Some("corre como administrador y macOS no deja cerrarlo desde aquí.".to_string());
    }
    let has = |pid: Option<u32>| {
        pid.is_some_and(|pid| app.processes.iter().any(|process| process.pid == pid))
    };
    if let Some(process) = app
        .processes
        .iter()
        .find(|process| ALWAYS_PROTECTED.contains(&process.name.as_str()))
    {
        return Some(format!(
            "{} lo necesita macOS para funcionar.",
            process.name
        ));
    }
    let is_monitoring = |process: &ProcessSample| process.name == MONITORING_NAME;
    if has(Some(guard.monitoring_pid)) || app.processes.iter().any(is_monitoring) {
        return Some("ahí corre monitoring.".to_string());
    }
    if has(guard.terminal_pid) {
        return Some("es la terminal desde donde abriste monitoring.".to_string());
    }
    if has(guard.caller_session_pid) {
        return Some("es la sesión del agente que te está ayudando ahora.".to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        grouping::group_processes,
        test_processes::{find, in_folder, process, unmeasured},
    };

    fn rows() -> Vec<AppGroup> {
        group_processes(vec![
            process(90, 1, "coreaudiod", "/usr/sbin/coreaudiod"),
            process(
                91,
                1,
                "Finder",
                "/Applications/Finder.app/Contents/MacOS/Finder",
            ),
            process(
                92,
                1,
                "Slack",
                "/Applications/Slack.app/Contents/MacOS/Slack",
            ),
            process(
                93,
                1,
                "Warp",
                "/Applications/Warp.app/Contents/MacOS/stable",
            ),
            process(94, 93, "monitoring", "/opt/cargo/bin/monitoring"),
            in_folder(
                process(95, 1, "claude", "/opt/homebrew/bin/claude"),
                "/Users/ana/code/huerto",
            ),
            in_folder(
                process(96, 1, "claude", "/opt/homebrew/bin/claude"),
                "/Users/ana/code/faro",
            ),
            unmeasured(process(97, 1, "vigia-agent", "/Library/Vigia/vigia-agent")),
        ])
    }

    fn guard() -> Guard {
        Guard {
            monitoring_pid: 94,
            terminal_pid: Some(93),
            caller_session_pid: Some(95),
        }
    }

    #[test]
    fn the_system_and_what_macos_needs_are_never_closed() {
        let rows = rows();
        assert!(why_protected(find(&rows, "Sistema"), &guard()).is_some());
        let finder = why_protected(find(&rows, "Finder"), &guard());
        assert_eq!(
            finder.as_deref(),
            Some("Finder lo necesita macOS para funcionar.")
        );
    }

    #[test]
    fn what_runs_as_administrator_is_not_closed() {
        let rows = rows();
        let why = why_protected(find(&rows, "vigia-agent"), &guard()).unwrap_or_default();
        assert!(why.starts_with("corre como administrador"), "{why}");
    }

    #[test]
    fn the_terminal_is_the_first_app_above_monitoring() {
        let rows = rows();
        assert_eq!(Guard::for_window(&rows, 94).terminal_pid, Some(93));
        assert_eq!(Guard::for_window(&rows, 92).terminal_pid, None);
    }

    #[test]
    fn monitoring_its_terminal_and_the_calling_session_are_kept() {
        let rows = rows();
        assert_eq!(
            why_protected(find(&rows, "monitoring"), &guard()).as_deref(),
            Some("ahí corre monitoring.")
        );
        assert!(why_protected(find(&rows, "Warp"), &guard()).is_some());
        assert!(why_protected(find(&rows, "Claude Code · huerto"), &guard()).is_some());
    }

    #[test]
    fn the_mcp_server_keeps_its_session_and_the_window() {
        let rows = rows();
        let guard = Guard::for_agent(&rows, 4242, 95);
        assert_eq!(guard.caller_session_pid, Some(95));
        assert!(why_protected(find(&rows, "Claude Code · huerto"), &guard).is_some());
        assert_eq!(
            why_protected(find(&rows, "monitoring"), &guard).as_deref(),
            Some("ahí corre monitoring.")
        );
    }

    #[test]
    fn an_app_and_another_session_can_be_closed() {
        let rows = rows();
        assert_eq!(why_protected(find(&rows, "Slack"), &guard()), None);
        assert_eq!(
            why_protected(find(&rows, "Claude Code · faro"), &guard()),
            None
        );
    }
}
