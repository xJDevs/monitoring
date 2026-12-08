//! `cerrar_app`: the permission first, then the same rules as the window (spec D), and every try
//! goes to the action log, refused or not.

use crate::{
    config::{
        action_log::{self, ActionOutcome, AgentAction},
        config_file::read_permission,
    },
    domain::{
        close_plan::{CloseTarget, plan_close},
        lookup::find_by_name,
        protection::Guard,
        snapshot::Snapshot,
    },
    system::{app_closer, clock::now_unix_seconds},
};

pub struct CloseCall<'a> {
    pub name: &'a str,
    pub is_forced: bool,
    /// «Claude», «Codex»: who asked, for the log.
    pub agent: &'a str,
}

/// What to tell the agent.
pub fn close_app(snapshot: &Snapshot, call: &CloseCall) -> String {
    if let Err(refusal) = read_permission().check_close(call.is_forced) {
        log(call, call.name, ActionOutcome::Refused, &refusal);
        return refusal;
    }
    let Some(target) = find_by_name(&snapshot.apps, call.name) else {
        return format!(
            "No encontré «{}». Usa la herramienta `apps` para ver los nombres.",
            call.name
        );
    };
    let name = match target {
        CloseTarget::App(app) => app.name.clone(),
        CloseTarget::Process { process, .. } => process.name.clone(),
    };
    let guard = Guard::for_agent(
        &snapshot.apps,
        std::process::id(),
        std::os::unix::process::parent_id(),
    );
    let (outcome, message) = match plan_close(target, &guard, call.is_forced) {
        Err(reason) => (ActionOutcome::Refused, format!("No se puede: {reason}")),
        Ok(plan) => match app_closer::close(&plan, &name) {
            Ok(message) if call.is_forced => (ActionOutcome::Forced, message),
            Ok(message) => (ActionOutcome::Closed, message),
            Err(message) => (ActionOutcome::Refused, message),
        },
    };
    log(call, &name, outcome, &message);
    message
}

fn log(call: &CloseCall, app: &str, outcome: ActionOutcome, message: &str) {
    let action = AgentAction {
        at_unix_seconds: now_unix_seconds(),
        agent: call.agent.to_string(),
        app: app.to_string(),
        outcome,
    };
    // The log is a record, not a condition: a close that happened is not undone if it fails.
    let _ = action_log::append(&action, message);
}
