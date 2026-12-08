//! Finding a row by the name an agent gives: «slack», «Claude Code · huerto», or a process name.

use super::{app_group::AppGroup, close_plan::CloseTarget};

/// The row with that name, ignoring case; if there is none, the first process with that name.
pub fn find_by_name<'a>(apps: &'a [AppGroup], name: &str) -> Option<CloseTarget<'a>> {
    let name = name.trim();
    if let Some(app) = apps.iter().find(|app| app.name.eq_ignore_ascii_case(name)) {
        return Some(CloseTarget::App(app));
    }
    apps.iter().find_map(|app| {
        app.processes
            .iter()
            .find(|process| process.name.eq_ignore_ascii_case(name))
            .map(|process| CloseTarget::Process { app, process })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{grouping::group_processes, test_processes::process};

    fn rows() -> Vec<AppGroup> {
        group_processes(vec![
            process(
                10,
                1,
                "Slack",
                "/Applications/Slack.app/Contents/MacOS/Slack",
            ),
            process(
                11,
                10,
                "Slack Helper",
                "/Applications/Slack.app/Contents/Frameworks/Slack Helper",
            ),
        ])
    }

    #[test]
    fn a_row_is_found_ignoring_case() {
        let rows = rows();
        assert!(matches!(
            find_by_name(&rows, " slack "),
            Some(CloseTarget::App(app)) if app.name == "Slack"
        ));
    }

    #[test]
    fn a_process_is_found_inside_its_row() {
        let rows = rows();
        assert!(matches!(
            find_by_name(&rows, "slack helper"),
            Some(CloseTarget::Process { process, .. }) if process.pid == 11
        ));
        assert!(find_by_name(&rows, "zorbulator").is_none());
    }
}
