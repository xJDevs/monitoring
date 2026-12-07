//! What a row is, in one line, whether it can be closed and what happens if it is.
//! Nothing is made up: what is not known says so, with its path.

use super::{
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

pub fn explain_app(app: &AppGroup) -> Explanation {
    match app.kind {
        AppKind::Bundle { .. } => Explanation {
            what_it_is: OPENED_BY_YOU.to_string(),
            can_close: Some(true),
            if_closed: Some(LIKE_CMD_Q.to_string()),
        },
        AppKind::System => Explanation {
            what_it_is: "Procesos de macOS: la Mac los necesita para funcionar.".to_string(),
            can_close: Some(false),
            if_closed: Some("Ábrelo con Enter para ver qué es cada uno.".to_string()),
        },
        AppKind::Developer => Explanation {
            what_it_is: "Lo que corre fuera de una app: la terminal, servidores, agentes."
                .to_string(),
            can_close: None,
            if_closed: Some("Ábrelo con Enter para ver cada proceso.".to_string()),
        },
    }
}

pub fn explain_process(process: &ProcessSample, kind: &AppKind) -> Explanation {
    if let Some(known) = find_known_process(&process.name) {
        return Explanation {
            what_it_is: known.what_it_is.to_string(),
            can_close: Some(false),
            if_closed: Some(known.if_closed.to_string()),
        };
    }
    if let AppKind::Bundle { .. } = kind {
        return Explanation {
            what_it_is: format!("Parte de una {}", OPENED_BY_YOU.to_lowercase()),
            can_close: Some(true),
            if_closed: Some(LIKE_CMD_Q.to_string()),
        };
    }
    Explanation {
        what_it_is: format!("No lo conozco. Está en {}", process.path),
        can_close: None,
        if_closed: None,
    }
}
