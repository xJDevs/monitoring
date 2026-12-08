//! «Cerrar» and «Forzar» in the window (spec D): what is protected says why not, forcing asks
//! first, and the closing runs in its own thread, so an app asking whether to save never freezes
//! the window.

use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

use eframe::egui::Context;

use super::rows::{Row, RowKey, RowTarget};
use crate::{
    domain::{
        close_plan::{CloseTarget, plan_close},
        protection::Guard,
        snapshot::Snapshot,
    },
    system::app_closer,
};

/// Forcing loses what is not saved, so it waits for a yes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceQuestion {
    pub key: RowKey,
    pub name: String,
}

pub enum CloseStep {
    Notice(String),
    AskToForce(ForceQuestion),
}

#[derive(Debug, Clone, Copy)]
pub struct CloseRequest {
    pub is_forced: bool,
    /// The yes to forcing was already given.
    pub is_confirmed: bool,
    /// In the demo nothing is closed: it says what would happen.
    pub is_demo: bool,
}

/// Runs each close in its own thread and hands back what happened.
pub struct Closer {
    sender: Sender<String>,
    receiver: Receiver<String>,
}

impl Closer {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self { sender, receiver }
    }

    pub fn request(
        &self,
        window: &Context,
        snapshot: &Snapshot,
        row: &Row,
        request: CloseRequest,
    ) -> CloseStep {
        let (target, name) = close_target(snapshot, row);
        let guard = Guard::for_window(&snapshot.apps, std::process::id());
        let plan = match plan_close(target, &guard, request.is_forced) {
            Ok(plan) => plan,
            Err(reason) => return CloseStep::Notice(format!("No se puede: {reason}")),
        };
        if request.is_forced && !request.is_confirmed {
            return CloseStep::AskToForce(ForceQuestion {
                key: row.key.clone(),
                name,
            });
        }
        if request.is_demo {
            let verb = if request.is_forced {
                "se forzaría el cierre de"
            } else {
                "se cerraría, como Cmd+Q,"
            };
            return CloseStep::Notice(format!("Demo: aquí {verb} {name}"));
        }
        let sender = self.sender.clone();
        let window = window.clone();
        let notice = format!("Cerrando {name}…");
        thread::spawn(move || {
            let outcome = app_closer::close(&plan, &name);
            if sender.send(outcome.unwrap_or_else(|error| error)).is_ok() {
                window.request_repaint();
            }
        });
        CloseStep::Notice(notice)
    }

    /// What the last close did, once it is done.
    pub fn finished(&self) -> Option<String> {
        self.receiver.try_iter().last()
    }
}

fn close_target<'a>(snapshot: &'a Snapshot, row: &Row) -> (CloseTarget<'a>, String) {
    match row.target {
        RowTarget::App(app_index) => {
            let app = &snapshot.apps[app_index];
            (CloseTarget::App(app), app.name.clone())
        }
        RowTarget::Process { app, process } => {
            let app = &snapshot.apps[app];
            let process = &app.processes[process];
            let target = CloseTarget::Process { app, process };
            (target, process.name.clone())
        }
    }
}
