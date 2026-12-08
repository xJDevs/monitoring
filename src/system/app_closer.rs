//! Carries out a close (spec D): asks an app to quit like Cmd+Q, or sends a signal to processes.

use std::{path::Path, process::Command};

use libc::pid_t;

use super::bundle_info::info_plist_value;
use crate::domain::close_plan::ClosePlan;

/// What happened, in words for the footer.
pub fn close(plan: &ClosePlan, name: &str) -> Result<String, String> {
    match plan {
        ClosePlan::Quit { bundle_path } => quit_app(bundle_path, name),
        ClosePlan::Signal { pids, is_forced } => signal(pids, *is_forced, name),
    }
}

/// Like Cmd+Q, by the app's bundle id; only if it is running, so it never opens it instead.
fn quit_app(bundle_path: &str, name: &str) -> Result<String, String> {
    let bundle_id = info_plist_value(Path::new(bundle_path), "CFBundleIdentifier")
        .filter(|bundle_id| is_plain_bundle_id(bundle_id))
        .ok_or_else(|| format!("No pude leer qué app es {name}."))?;
    let script = format!(
        r#"if application id "{bundle_id}" is running then tell application id "{bundle_id}" to quit"#
    );
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .output()
        .map_err(|error| format!("No pude pedirle a {name} que se cierre: {error}"))?;
    if output.status.success() {
        Ok(format!(
            "Le pedí a {name} que se cierre; si hay algo sin guardar, te pregunta."
        ))
    } else {
        let reason = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(format!("{name} no se quiso cerrar: {reason}"))
    }
}

/// A bundle id goes inside the script: only letters, digits, dots and dashes are let in.
fn is_plain_bundle_id(bundle_id: &str) -> bool {
    bundle_id
        .chars()
        .all(|char| char.is_ascii_alphanumeric() || matches!(char, '.' | '-' | '_'))
}

fn signal(pids: &[u32], is_forced: bool, name: &str) -> Result<String, String> {
    let signal = if is_forced {
        libc::SIGKILL
    } else {
        libc::SIGTERM
    };
    let failed = pids
        .iter()
        .filter_map(|pid| pid_t::try_from(*pid).ok())
        // SAFETY: `kill` only sends a signal; a pid that already ended just fails.
        .filter(|pid| unsafe { libc::kill(*pid, signal) } != 0)
        .count();
    match (failed, is_forced) {
        (0, true) => Ok(format!("Forcé el cierre de {name}.")),
        (0, false) => Ok(format!("Cerré {name}.")),
        (failed, _) if failed == pids.len() => Err(format!("No pude cerrar {name}.")),
        (failed, _) => Ok(format!(
            "Cerré {name}; {failed} de sus procesos ya no estaban o no se dejaron."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_bundle_id_goes_into_the_script() {
        assert!(is_plain_bundle_id("com.example.huerto-app"));
        assert!(!is_plain_bundle_id(r#"x" to quit & do shell script "rm"#));
    }
}
