//! What each tool answers, in plain Spanish text an agent can pass on as it is. The numbers are
//! the same ones the window shows.

use crate::domain::{
    app_group::{AppGroup, AppKind},
    close_plan::CloseTarget,
    explanation::{explain_app, explain_process},
    format::{format_bytes, format_count, format_gigabytes_number, format_percent},
    protection::{Guard, why_protected},
    snapshot::Snapshot,
    status_light::StatusLevel,
};

const SUMMARY_APP_COUNT: usize = 10;
const UNMEASURED: &str = "—";

/// `resumen`: the status light, the memory and the 10 heaviest apps.
pub fn summary_text(snapshot: &Snapshot) -> String {
    let status = &snapshot.status;
    let color = match status.level {
        StatusLevel::Fine => "verde",
        StatusLevel::Tight => "amarillo",
        StatusLevel::Squeezed => "rojo",
    };
    let memory = &snapshot.memory;
    let mut lines = vec![
        format!(
            "Semáforo {color}: {}. {} {}",
            status.level.label(),
            status.level.meaning(),
            status.advice()
        ),
        format!(
            "Memoria en uso: {} de {} GB · en disco (swap): {} · procesador: {}",
            format_gigabytes_number(memory.used_bytes),
            format_gigabytes_number(memory.total_bytes),
            format_bytes(memory.swap_used_bytes),
            format_percent(snapshot.cpu_percent)
        ),
        format!("Las {SUMMARY_APP_COUNT} apps que más memoria usan:"),
    ];
    lines.extend(snapshot.apps.iter().take(SUMMARY_APP_COUNT).map(app_line));
    lines.join("\n")
}

/// `apps`: every row, heaviest first.
pub fn apps_text(snapshot: &Snapshot) -> String {
    let mut lines = vec![format!(
        "{}, de la que más memoria usa a la que menos:",
        format_count(snapshot.apps.len(), "app", "apps")
    )];
    lines.extend(snapshot.apps.iter().map(app_line));
    lines.join("\n")
}

/// «- Slack (app): 1,1 GB · 3 % · 12 procesos».
fn app_line(app: &AppGroup) -> String {
    let (memory, cpu) = if app.is_measured() {
        (
            format_bytes(app.memory_bytes()),
            format_percent(app.cpu_percent()),
        )
    } else {
        (UNMEASURED.to_string(), UNMEASURED.to_string())
    };
    let mut line = format!(
        "- {} ({}): {memory} · {cpu} · {}",
        app.name,
        kind_text(&app.kind),
        format_count(app.process_count(), "proceso", "procesos")
    );
    let unmeasured = app.unmeasured_count();
    if unmeasured > 0 && app.is_measured() {
        line.push_str(&format!(" · macOS no deja medir {unmeasured}"));
    }
    line
}

fn kind_text(kind: &AppKind) -> String {
    match kind {
        AppKind::Bundle { .. } => "app".to_string(),
        AppKind::Project {
            agent,
            session_count,
            ..
        } => format!(
            "proyecto de {}, {}",
            agent.label(),
            format_count(*session_count, "sesión", "sesiones")
        ),
        AppKind::Ownerless { .. } => "sin dueño".to_string(),
        AppKind::System => "macOS".to_string(),
        AppKind::Loose => "programa suelto".to_string(),
    }
}

/// `explicar`: the same as the window's panel, plus whether it can be closed right now.
pub fn explain_text(target: CloseTarget, guard: &Guard) -> String {
    let (name, explanation, app) = match target {
        CloseTarget::App(app) => (app.name.as_str(), explain_app(app), app),
        CloseTarget::Process { app, process } => (
            process.name.as_str(),
            explain_process(process, &app.kind),
            app,
        ),
    };
    let can_close = match (why_protected(app, guard), explanation.can_close) {
        (Some(reason), _) => format!("No: {reason}"),
        (None, Some(true)) => "Sí.".to_string(),
        (None, Some(false)) => "No.".to_string(),
        (None, None) => "No se sabe qué es: mejor no.".to_string(),
    };
    let mut lines = vec![
        format!("{name} ({}): {}", app.name, explanation.what_it_is),
        format!("¿Se puede cerrar? {can_close}"),
    ];
    lines.extend(explanation.if_closed);
    lines.push(match target {
        CloseTarget::App(app) => app_line(app).replacen("- ", "Ahora: ", 1),
        CloseTarget::Process { process, .. } if process.is_measured => format!(
            "Ahora: {} · {}",
            format_bytes(process.memory_bytes),
            format_percent(process.cpu_percent)
        ),
        CloseTarget::Process { .. } => "Ahora: macOS no deja medirlo.".to_string(),
    });
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{demo_snapshot::demo_snapshot, lookup::find_by_name};

    #[test]
    fn the_summary_starts_with_the_light_and_lists_ten_apps() {
        let snapshot = demo_snapshot(0);
        let summary = summary_text(&snapshot);
        assert!(summary.starts_with("Semáforo amarillo"), "{summary}");
        let app_lines = summary
            .lines()
            .filter(|line| line.starts_with("- "))
            .count();
        assert_eq!(app_lines, SUMMARY_APP_COUNT.min(snapshot.apps.len()));
    }

    #[test]
    fn every_app_has_its_line() {
        let snapshot = demo_snapshot(0);
        let apps = apps_text(&snapshot);
        assert_eq!(apps.lines().count(), snapshot.apps.len() + 1);
    }

    #[test]
    fn explaining_the_system_says_it_cannot_be_closed() {
        let snapshot = demo_snapshot(0);
        let target = find_by_name(&snapshot.apps, "sistema");
        let text = target.map(|target| explain_text(target, &Guard::default()));
        let text = text.unwrap_or_default();
        assert!(
            text.contains("¿Se puede cerrar? No: es parte de macOS"),
            "{text}"
        );
    }
}
