//! Spec B: which row each process belongs to. Each one climbs the chain of who launched it: an agent
//! session takes everything under it, grouped by project; what was left without an owner goes apart;
//! the rest goes by its `.app`, to «Sistema», or by its name.

use std::collections::HashMap;

use super::{
    agent::Agent,
    app_group::{AppGroup, AppKind, ProcessSample, SYSTEM_GROUP_NAME},
};

const LAUNCHD_PID: u32 = 1;
/// How far up the chain to look: real chains are a handful long; this only stops a loop.
const MAX_CHAIN_LENGTH: usize = 64;
const SESSION_TEMP_PREFIXES: [&str; 2] = ["/private/tmp/claude-", "/tmp/claude-"];
/// Apps that ship with macOS but are opened by you, like Notes.
const SYSTEM_APPS_PREFIX: &str = "/System/Applications/";
const SYSTEM_PATH_PREFIXES: [&str; 4] = ["/System/", "/usr/libexec/", "/usr/sbin/", "/sbin/"];
const NO_FOLDER: &str = "sin carpeta";
const SESSION_TEMP_ORIGIN: &str = "una sesión de Claude Code";

/// The row a process goes to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum RowKey {
    Bundle { bundle_path: String },
    Project { agent: Agent, project: String },
    Ownerless { origin: String },
    System,
    Loose { name: String },
}

/// A live agent session: the folder it started in and the project that folder is.
struct Session {
    folder: String,
    project: String,
}

/// One row per app, project, ownerless origin, «Sistema» and loose program, in the order first seen.
pub fn group_processes(processes: Vec<ProcessSample>) -> Vec<AppGroup> {
    let keys = row_keys(&processes);
    let mut order: Vec<RowKey> = Vec::new();
    let mut members: HashMap<RowKey, Vec<ProcessSample>> = HashMap::new();
    for (process, key) in processes.into_iter().zip(keys) {
        if !members.contains_key(&key) {
            order.push(key.clone());
        }
        members.entry(key).or_default().push(process);
    }
    order
        .into_iter()
        .map(|key| {
            let processes = members.remove(&key).unwrap_or_default();
            into_group(key, processes)
        })
        .collect()
}

fn row_keys(processes: &[ProcessSample]) -> Vec<RowKey> {
    let by_pid: HashMap<u32, &ProcessSample> = processes
        .iter()
        .map(|process| (process.pid, process))
        .collect();
    let sessions: Vec<Session> = processes
        .iter()
        .filter(|process| Agent::from_process_name(&process.name).is_some())
        .filter_map(|process| {
            let folder = process.working_directory.clone()?;
            let project = project_name(Some(&folder));
            Some(Session { folder, project })
        })
        .collect();
    processes
        .iter()
        .map(|process| row_key(process, &by_pid, &sessions))
        .collect()
}

fn row_key(
    process: &ProcessSample,
    by_pid: &HashMap<u32, &ProcessSample>,
    sessions: &[Session],
) -> RowKey {
    let mut current = Some(process);
    for _ in 0..MAX_CHAIN_LENGTH {
        let Some(ancestor) = current else { break };
        if let Some(agent) = Agent::from_process_name(&ancestor.name) {
            let project = project_name(ancestor.working_directory.as_deref());
            return RowKey::Project { agent, project };
        }
        if is_ownerless(ancestor) {
            let origin = ownerless_origin(ancestor, sessions);
            return RowKey::Ownerless { origin };
        }
        current = ancestor
            .parent_pid
            .filter(|parent_pid| *parent_pid != ancestor.pid)
            .and_then(|parent_pid| by_pid.get(&parent_pid).copied());
    }
    own_row_key(process)
}

/// Its launcher ended (macOS handed it to `launchd`) and it looks abandoned.
fn is_ownerless(process: &ProcessSample) -> bool {
    let started_in_session_temp = process
        .working_directory
        .as_deref()
        .is_some_and(is_session_temp);
    process.parent_pid == Some(LAUNCHD_PID)
        && (process.is_automated_browser || started_in_session_temp)
}

fn ownerless_origin(process: &ProcessSample, sessions: &[Session]) -> String {
    let folder = process.working_directory.as_deref();
    let live_session = folder.and_then(|folder| {
        sessions
            .iter()
            .find(|session| is_inside(folder, &session.folder))
    });
    match (live_session, folder) {
        (Some(session), _) => session.project.clone(),
        (None, Some(folder)) if is_session_temp(folder) => SESSION_TEMP_ORIGIN.to_string(),
        (None, folder) => project_name(folder),
    }
}

fn own_row_key(process: &ProcessSample) -> RowKey {
    let path = process.path.as_str();
    let is_system_app = path.starts_with(SYSTEM_APPS_PREFIX);
    let is_system = path.is_empty()
        || SYSTEM_PATH_PREFIXES
            .iter()
            .any(|prefix| path.starts_with(prefix));
    match outermost_bundle(path) {
        Some(bundle_path) if is_system_app || !is_system => RowKey::Bundle { bundle_path },
        _ if is_system => RowKey::System,
        _ => RowKey::Loose {
            name: process.name.clone(),
        },
    }
}

fn into_group(key: RowKey, processes: Vec<ProcessSample>) -> AppGroup {
    let (name, kind) = match key {
        RowKey::Bundle { bundle_path } => {
            (bundle_name(&bundle_path), AppKind::Bundle { bundle_path })
        }
        RowKey::Project { agent, project } => {
            let session_count = processes
                .iter()
                .filter(|process| Agent::from_process_name(&process.name) == Some(agent))
                .count();
            let name = format!("{} · {project}", agent.label());
            let kind = AppKind::Project {
                agent,
                project,
                session_count,
            };
            (name, kind)
        }
        RowKey::Ownerless { origin } => (
            format!("Sin dueño · {origin}"),
            AppKind::Ownerless { origin },
        ),
        RowKey::System => (SYSTEM_GROUP_NAME.to_string(), AppKind::System),
        RowKey::Loose { name } => (name, AppKind::Loose),
    };
    AppGroup {
        name,
        kind,
        processes,
    }
}

/// `/Applications/Google Chrome.app/Contents/Frameworks/…` gives `/Applications/Google Chrome.app`:
/// the outermost `.app`, so helpers inside it add up to it.
fn outermost_bundle(path: &str) -> Option<String> {
    let end = match path.find(".app/") {
        Some(index) => index,
        None if path.ends_with(".app") => path.len() - ".app".len(),
        None => return None,
    };
    Some(path[..end + ".app".len()].to_string())
}

fn bundle_name(bundle_path: &str) -> String {
    let file_name = bundle_path.rsplit('/').next().unwrap_or(bundle_path);
    file_name
        .strip_suffix(".app")
        .unwrap_or(file_name)
        .to_string()
}

/// The project is the name of the folder a session started in.
fn project_name(folder: Option<&str>) -> String {
    folder
        .map(|folder| folder.trim_end_matches('/'))
        .and_then(|folder| folder.rsplit('/').next())
        .filter(|name| !name.is_empty())
        .unwrap_or(NO_FOLDER)
        .to_string()
}

fn is_session_temp(folder: &str) -> bool {
    SESSION_TEMP_PREFIXES
        .iter()
        .any(|prefix| folder.starts_with(prefix))
}

fn is_inside(folder: &str, parent: &str) -> bool {
    let parent = parent.trim_end_matches('/');
    folder == parent
        || folder
            .strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with('/'))
}
