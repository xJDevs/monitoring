//! Spec D: what closing a row means. An app is asked to quit like Cmd+Q; what has no `.app` gets
//! `SIGTERM`; forcing sends `SIGKILL` to every process. What is protected is never closed.

use super::{
    app_group::{AppGroup, AppKind, ProcessSample},
    protection::{Guard, why_protected},
};

/// What was selected: a whole row, or one of its processes.
#[derive(Debug, Clone, Copy)]
pub enum CloseTarget<'a> {
    App(&'a AppGroup),
    Process {
        app: &'a AppGroup,
        process: &'a ProcessSample,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosePlan {
    /// Ask the app to quit, like Cmd+Q: it may ask whether to save.
    Quit { bundle_path: String },
    /// `SIGTERM` asks each process to end; `SIGKILL` (forced) ends it at once.
    Signal { pids: Vec<u32>, is_forced: bool },
}

/// How to close it, or why it cannot be closed (to show after «No se puede: »).
pub fn plan_close(
    target: CloseTarget,
    guard: &Guard,
    is_forced: bool,
) -> Result<ClosePlan, String> {
    let app = match target {
        CloseTarget::App(app) | CloseTarget::Process { app, .. } => app,
    };
    if let Some(reason) = why_protected(app, guard) {
        return Err(reason);
    }
    match target {
        CloseTarget::Process { process, .. } if !process.is_measured => {
            Err("corre como administrador y macOS no deja cerrarlo desde aquí.".to_string())
        }
        CloseTarget::Process { process, .. } => Ok(ClosePlan::Signal {
            pids: vec![process.pid],
            is_forced,
        }),
        CloseTarget::App(app) => Ok(match &app.kind {
            AppKind::Bundle { bundle_path } if !is_forced => ClosePlan::Quit {
                bundle_path: bundle_path.clone(),
            },
            _ => ClosePlan::Signal {
                pids: app
                    .processes
                    .iter()
                    .filter(|process| process.is_measured)
                    .map(|process| process.pid)
                    .collect(),
                is_forced,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        grouping::group_processes,
        test_processes::{CHROME_BINARY, CHROME_HELPER, find, in_folder, process},
    };

    fn rows() -> Vec<AppGroup> {
        group_processes(vec![
            process(10, 1, "Google Chrome", CHROME_BINARY),
            process(11, 10, "Google Chrome Helper (Renderer)", CHROME_HELPER),
            in_folder(
                process(20, 1, "claude", "/opt/homebrew/bin/claude"),
                "/Users/ana/code/huerto",
            ),
            process(21, 20, "node", "/opt/homebrew/bin/node"),
            process(30, 1, "ffmpeg", "/opt/homebrew/bin/ffmpeg"),
            process(40, 1, "WindowServer", ""),
        ])
    }

    fn guard() -> Guard {
        Guard {
            monitoring_pid: 99,
            ..Guard::default()
        }
    }

    #[test]
    fn an_app_is_asked_to_quit_and_forcing_kills_all_its_processes() {
        let rows = rows();
        let chrome = CloseTarget::App(find(&rows, "Google Chrome"));
        assert_eq!(
            plan_close(chrome, &guard(), false),
            Ok(ClosePlan::Quit {
                bundle_path: "/Applications/Google Chrome.app".to_string()
            })
        );
        assert_eq!(
            plan_close(chrome, &guard(), true),
            Ok(ClosePlan::Signal {
                pids: vec![10, 11],
                is_forced: true
            })
        );
    }

    #[test]
    fn without_an_app_every_process_gets_sigterm() {
        let rows = rows();
        let project = CloseTarget::App(find(&rows, "Claude Code · huerto"));
        assert_eq!(
            plan_close(project, &guard(), false),
            Ok(ClosePlan::Signal {
                pids: vec![20, 21],
                is_forced: false
            })
        );
    }

    #[test]
    fn one_process_closes_alone() {
        let rows = rows();
        let app = find(&rows, "Google Chrome");
        let target = CloseTarget::Process {
            app,
            process: &app.processes[1],
        };
        assert_eq!(
            plan_close(target, &guard(), false),
            Ok(ClosePlan::Signal {
                pids: vec![11],
                is_forced: false
            })
        );
    }

    #[test]
    fn the_system_is_never_closed_not_even_forcing() {
        let rows = rows();
        let system = find(&rows, "Sistema");
        for target in [
            CloseTarget::App(system),
            CloseTarget::Process {
                app: system,
                process: &system.processes[0],
            },
        ] {
            let refusal = plan_close(target, &guard(), true);
            assert!(refusal.is_err(), "{refusal:?}");
        }
    }
}
