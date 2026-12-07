//! Spec B with invented processes: apps added up, sessions by project, what was left without owner.

use super::{
    agent::Agent,
    app_group::AppKind,
    grouping::group_processes,
    test_processes::{
        CHROME_BINARY, CHROME_HELPER, MIB, automated, find, in_folder, names, process, using,
    },
};

const CLAUDE_APP: &str = "/Applications/Claude.app/Contents/MacOS/Claude";
const DISCLAIMER: &str = "/Applications/Claude.app/Contents/Helpers/disclaimer";
const CLAUDE_CODE: &str = "/opt/homebrew/bin/claude";
const PYTHON: &str = "/opt/homebrew/bin/python3";
const NODE: &str = "/opt/homebrew/bin/node";
const ORCHARD: &str = "/Users/ana/code/huerto";
const LIGHTHOUSE: &str = "/Users/ana/code/faro";
const SESSION_TEMP: &str = "/private/tmp/claude-501/s/123/scratchpad";

#[test]
fn forty_chrome_processes_are_one_row_with_their_sum() {
    let mut processes = vec![using(
        process(500, 1, "Google Chrome", CHROME_BINARY),
        400,
        6.0,
    )];
    for pid in 501..540 {
        processes.push(using(
            process(pid, 500, "Google Chrome Helper (Renderer)", CHROME_HELPER),
            70,
            0.5,
        ));
    }
    let groups = group_processes(processes);
    assert_eq!(names(&groups), ["Google Chrome"]);
    let chrome = &groups[0];
    assert_eq!(chrome.process_count(), 40);
    assert_eq!(chrome.memory_bytes(), (400 + 39 * 70) * MIB);
    assert!((chrome.cpu_percent() - 25.5).abs() < 0.01);
    let bundle_path = "/Applications/Google Chrome.app".to_string();
    assert_eq!(chrome.kind, AppKind::Bundle { bundle_path });
}

/// The Claude app opens two sessions in «huerto» and one in «faro»; each one starts its MCP.
fn three_sessions_in_two_projects() -> Vec<super::app_group::ProcessSample> {
    let mut processes = vec![process(10, 1, "Claude", CLAUDE_APP)];
    for (session_pid, folder) in [(100, ORCHARD), (200, ORCHARD), (300, LIGHTHOUSE)] {
        processes.push(process(session_pid - 1, 10, "disclaimer", DISCLAIMER));
        processes.push(in_folder(
            process(session_pid, session_pid - 1, "claude", CLAUDE_CODE),
            folder,
        ));
        processes.push(in_folder(
            process(session_pid + 1, session_pid, "python3", PYTHON),
            folder,
        ));
        processes.push(process(session_pid + 2, session_pid + 1, "node", NODE));
    }
    processes
}

#[test]
fn sessions_add_up_by_project_with_everything_they_launched() {
    let groups = group_processes(three_sessions_in_two_projects());
    let orchard = find(&groups, "Claude Code · huerto");
    assert_eq!(orchard.process_count(), 6);
    let kind = AppKind::Project {
        agent: Agent::ClaudeCode,
        project: "huerto".to_string(),
        session_count: 2,
    };
    assert_eq!(orchard.kind, kind);
    let lighthouse = find(&groups, "Claude Code · faro");
    assert_eq!(lighthouse.process_count(), 3);
    assert_eq!(find(&groups, "Claude").process_count(), 4);
}

#[test]
fn a_chrome_opened_by_a_session_belongs_to_that_session() {
    let mut processes = three_sessions_in_two_projects();
    processes.push(automated(process(400, 302, "Google Chrome", CHROME_BINARY)));
    processes.push(process(
        401,
        400,
        "Google Chrome Helper (Renderer)",
        CHROME_HELPER,
    ));
    let groups = group_processes(processes);
    assert_eq!(find(&groups, "Claude Code · faro").process_count(), 5);
    assert!(!names(&groups).contains(&"Google Chrome"));
}

#[test]
fn an_automated_chrome_left_to_launchd_has_no_owner() {
    let mut processes = three_sessions_in_two_projects();
    processes.push(in_folder(
        automated(process(600, 1, "Google Chrome", CHROME_BINARY)),
        SESSION_TEMP,
    ));
    processes.push(process(
        601,
        600,
        "Google Chrome Helper (Renderer)",
        CHROME_HELPER,
    ));
    processes.push(in_folder(
        automated(process(700, 1, "Google Chrome", CHROME_BINARY)),
        "/Users/ana/code/huerto/render",
    ));
    processes.push(process(800, 1, "Google Chrome", CHROME_BINARY));
    let groups = group_processes(processes);
    let from_temp = find(&groups, "Sin dueño · una sesión de Claude Code");
    assert_eq!(from_temp.process_count(), 2);
    assert_eq!(find(&groups, "Sin dueño · huerto").process_count(), 1);
    assert_eq!(find(&groups, "Google Chrome").process_count(), 1);
}

#[test]
fn macos_goes_to_system_and_loose_programs_go_by_name() {
    let processes = vec![
        process(0, 0, "kernel_task", ""),
        process(90, 1, "coreaudiod", "/usr/sbin/coreaudiod"),
        process(
            91,
            1,
            "Finder",
            "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder",
        ),
        process(
            92,
            1,
            "Notes",
            "/System/Applications/Notes.app/Contents/MacOS/Notes",
        ),
        process(93, 50, "ffmpeg", "/opt/homebrew/bin/ffmpeg"),
        process(94, 50, "ffmpeg", "/opt/homebrew/bin/ffmpeg"),
    ];
    let groups = group_processes(processes);
    assert_eq!(names(&groups), ["Sistema", "Notes", "ffmpeg"]);
    assert_eq!(find(&groups, "Sistema").process_count(), 3);
    assert_eq!(find(&groups, "ffmpeg").kind, AppKind::Loose);
}

#[test]
fn a_loop_in_the_chain_does_not_hang() {
    let processes = vec![
        process(5, 6, "uno", "/opt/uno"),
        process(6, 5, "dos", "/opt/dos"),
    ];
    assert_eq!(names(&group_processes(processes)), ["uno", "dos"]);
}

#[test]
fn a_session_without_a_readable_folder_still_counts() {
    let groups = group_processes(vec![process(100, 1, "codex", "/opt/homebrew/bin/codex")]);
    assert_eq!(names(&groups), ["Codex · sin carpeta"]);
}
