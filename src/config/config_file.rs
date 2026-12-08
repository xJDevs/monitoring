//! `~/.config/monitoring/config.toml`: the permission. It is read on every close, so a change
//! counts at once; if it does not exist, it is written with `mirar`.

use std::{fs, path::PathBuf};

use serde::Deserialize;

use super::permission::Permission;

const DEFAULT_CONFIG: &str = "\
# Qué puede hacer un agente (Claude Code, Codex) con monitoring. Deja una sola línea «permiso».
# mirar: consulta, nunca cierra nada.
permiso = \"mirar\"
# cerrar-apps: además cierra apps como Cmd+Q; nunca fuerza ni cierra lo protegido.
# permiso = \"cerrar-apps\"
# forzar: además puede forzar el cierre; nunca lo protegido.
# permiso = \"forzar\"
";

#[derive(Deserialize)]
struct ConfigFile {
    permiso: Option<String>,
}

/// `~/.config/monitoring`, where the permission and the action log live.
pub fn config_folder() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").join("monitoring"))
}

/// The permission in `config.toml`. Anything unreadable counts as `mirar`.
pub fn read_permission() -> Permission {
    let Some(path) = config_folder().map(|folder| folder.join("config.toml")) else {
        return Permission::Look;
    };
    match fs::read_to_string(&path) {
        Ok(text) => parse_permission(&text),
        Err(_) => {
            if let Some(folder) = path.parent() {
                let _ = fs::create_dir_all(folder);
            }
            let _ = fs::write(&path, DEFAULT_CONFIG);
            Permission::Look
        }
    }
}

fn parse_permission(text: &str) -> Permission {
    toml::from_str::<ConfigFile>(text)
        .ok()
        .and_then(|config| config.permiso)
        .and_then(|value| Permission::from_config_value(&value))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_it_writes_says_mirar() {
        assert_eq!(parse_permission(DEFAULT_CONFIG), Permission::Look);
    }

    #[test]
    fn the_line_johel_changes_is_the_one_that_counts() {
        let changed = DEFAULT_CONFIG.replace("permiso = \"mirar\"", "# permiso = \"mirar\"");
        let changed = changed.replacen(
            "# permiso = \"cerrar-apps\"",
            "permiso = \"cerrar-apps\"",
            1,
        );
        assert_eq!(parse_permission(&changed), Permission::CloseApps);
    }

    #[test]
    fn anything_unreadable_only_looks() {
        assert_eq!(parse_permission("permiso = \"todo\""), Permission::Look);
        assert_eq!(parse_permission("permiso = "), Permission::Look);
        assert_eq!(parse_permission(""), Permission::Look);
    }
}
