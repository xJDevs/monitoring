//! What a row is, in one line, whether it can be closed and what happens if it is (spec C).
//! Nothing is made up: what is not known says so, with its path.

use super::{
    agent::Agent,
    app_group::{AppGroup, AppKind, ProcessSample},
    known_processes::find_known_process,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub what_it_is: String,
    /// `None` when it is not known: then nothing is promised.
    pub can_close: Option<bool>,
    pub if_closed: Option<String>,
}

const OPENED_BY_YOU: &str = "App que abriste tú.";
const LIKE_CMD_Q: &str = "Cerrarla es como Cmd+Q: si hay algo sin guardar, te pregunta.";
const LEFT_RUNNING: &str = "Quedó abierto: quien lo lanzó ya terminó y nadie lo está usando.";
const LOSES_NOTHING: &str = "Cerrarlo no pierde nada.";
const RUNS_AS_ADMINISTRATOR: &str =
    "Corre como administrador: macOS no deja medirlo ni cerrarlo desde aquí.";

pub fn explain_app(app: &AppGroup) -> Explanation {
    let explanation = explain_app_kind(app);
    if app.is_measured() || app.kind == AppKind::System {
        return explanation;
    }
    as_administrator(explanation)
}

pub fn explain_process(process: &ProcessSample, kind: &AppKind) -> Explanation {
    let explanation = explain_process_kind(process, kind);
    if process.is_measured || *kind == AppKind::System {
        return explanation;
    }
    as_administrator(explanation)
}

/// What it is stays; what can be done about it does not.
fn as_administrator(explanation: Explanation) -> Explanation {
    Explanation {
        can_close: Some(false),
        if_closed: Some(RUNS_AS_ADMINISTRATOR.to_string()),
        ..explanation
    }
}

fn explain_app_kind(app: &AppGroup) -> Explanation {
    match &app.kind {
        AppKind::Bundle { .. } => closable(OPENED_BY_YOU.to_string(), LIKE_CMD_Q.to_string()),
        AppKind::Project { agent, project, .. } => closable(
            format!(
                "Sesiones de {} abiertas en {project}, con lo que lanzaron.",
                agent.label()
            ),
            sessions_if_closed(*agent),
        ),
        AppKind::Ownerless { .. } => closable(LEFT_RUNNING.to_string(), LOSES_NOTHING.to_string()),
        AppKind::System => Explanation {
            what_it_is: "Procesos de macOS: la Mac los necesita para funcionar.".to_string(),
            can_close: Some(false),
            if_closed: Some("Ábrelo con Enter para ver qué es cada uno.".to_string()),
        },
        AppKind::Loose => unknown(app.processes.first().map_or("", |process| &process.path)),
    }
}

fn explain_process_kind(process: &ProcessSample, kind: &AppKind) -> Explanation {
    if let Some(known) = find_known_process(&process.name) {
        return Explanation {
            what_it_is: known.what_it_is.to_string(),
            can_close: Some(false),
            if_closed: Some(known.if_closed.to_string()),
        };
    }
    match kind {
        AppKind::Bundle { .. } => closable(
            format!("Parte de una {}", OPENED_BY_YOU.to_lowercase()),
            LIKE_CMD_Q.to_string(),
        ),
        AppKind::Project { agent, project, .. } => match Agent::from_process_name(&process.name) {
            Some(_) => closable(
                format!("Una sesión de {} abierta en {project}.", agent.label()),
                sessions_if_closed(*agent),
            ),
            None => Explanation {
                what_it_is: format!(
                    "Lo lanzó una sesión de {} en {project}. Está en {}",
                    agent.label(),
                    process.path
                ),
                can_close: None,
                if_closed: None,
            },
        },
        AppKind::Ownerless { .. } => closable(LEFT_RUNNING.to_string(), LOSES_NOTHING.to_string()),
        AppKind::System | AppKind::Loose => unknown(&process.path),
    }
}

fn closable(what_it_is: String, if_closed: String) -> Explanation {
    Explanation {
        what_it_is,
        can_close: Some(true),
        if_closed: Some(if_closed),
    }
}

fn sessions_if_closed(agent: Agent) -> String {
    format!(
        "Cerrarlas corta lo que estén haciendo; la conversación queda guardada ({}).",
        agent.resume_command()
    )
}

fn unknown(path: &str) -> Explanation {
    let where_it_is = if path.is_empty() {
        "macOS no deja ver dónde está.".to_string()
    } else {
        format!("Está en {path}")
    };
    Explanation {
        what_it_is: format!("No lo conozco. {where_it_is}"),
        can_close: None,
        if_closed: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        grouping::group_processes,
        test_processes::{find, in_folder, process, unmeasured},
    };

    #[test]
    fn what_runs_as_administrator_is_never_offered_to_close() {
        let agent = unmeasured(process(
            70,
            1,
            "vigia-agent",
            "/Library/Vigia/vigia-agent.app/Contents/MacOS/vigia-agent",
        ));
        let groups = group_processes(vec![agent.clone()]);
        let app = find(&groups, "vigia-agent");
        assert!(!app.is_measured());
        for explanation in [explain_app(app), explain_process(&agent, &app.kind)] {
            assert_eq!(explanation.can_close, Some(false));
            let if_closed = explanation.if_closed.unwrap_or_default();
            assert!(
                if_closed.starts_with("Corre como administrador"),
                "{if_closed}"
            );
        }
    }

    #[test]
    fn mds_stores_says_what_it_is_and_not_to_close_it() {
        let process = process(591, 1, "mds_stores", "/System/Library/mds_stores");
        let explanation = explain_process(&process, &AppKind::System);
        assert_eq!(
            explanation.what_it_is,
            "Spotlight indexando tus archivos. Baja solo cuando termina."
        );
        assert_eq!(explanation.can_close, Some(false));
    }

    #[test]
    fn an_unknown_name_is_never_made_up() {
        let process = process(42, 1, "zorbulator", "/opt/zorb/zorbulator");
        let explanation = explain_process(&process, &AppKind::Loose);
        assert_eq!(
            explanation.what_it_is,
            "No lo conozco. Está en /opt/zorb/zorbulator"
        );
        assert_eq!(explanation.can_close, None);
    }

    #[test]
    fn an_app_closes_like_cmd_q() {
        let kind = AppKind::Bundle {
            bundle_path: "/Applications/Slack.app".to_string(),
        };
        let app = AppGroup {
            name: "Slack".to_string(),
            kind,
            processes: vec![process(
                92,
                1,
                "Slack",
                "/Applications/Slack.app/Contents/MacOS/Slack",
            )],
        };
        let explanation = explain_app(&app);
        assert_eq!(explanation.what_it_is, "App que abriste tú.");
        assert_eq!(explanation.can_close, Some(true));
    }

    #[test]
    fn a_project_says_where_its_sessions_are_and_how_to_resume() {
        let session = in_folder(
            process(100, 1, "claude", "/opt/homebrew/bin/claude"),
            "/Users/ana/code/huerto",
        );
        let groups = group_processes(vec![session]);
        let explanation = explain_app(find(&groups, "Claude Code · huerto"));
        assert_eq!(
            explanation.what_it_is,
            "Sesiones de Claude Code abiertas en huerto, con lo que lanzaron."
        );
        let if_closed = explanation.if_closed.unwrap_or_default();
        assert!(if_closed.contains("claude --resume"), "{if_closed}");
    }
}
