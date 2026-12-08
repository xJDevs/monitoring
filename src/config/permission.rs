//! What an agent may do through the MCP server (spec E). Johel picks it in `config.toml`; by
//! default it only looks.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Permission {
    /// `mirar`: it asks, it never closes.
    #[default]
    Look,
    /// `cerrar-apps`: it closes like Cmd+Q, never forces.
    CloseApps,
    /// `forzar`: it may also force.
    Force,
}

impl Permission {
    pub fn from_config_value(value: &str) -> Option<Self> {
        match value.trim() {
            "mirar" => Some(Self::Look),
            "cerrar-apps" => Some(Self::CloseApps),
            "forzar" => Some(Self::Force),
            _ => None,
        }
    }

    /// `Err` with what the agent is told. What is protected is refused later, whatever this says.
    pub fn check_close(self, is_forced: bool) -> Result<(), String> {
        match (self, is_forced) {
            (Self::Look, _) => Err(
                "No tengo permiso: cámbialo en config.toml (~/.config/monitoring/config.toml)."
                    .to_string(),
            ),
            (Self::CloseApps, true) => Err(
                "No tengo permiso para forzar: con «cerrar-apps» solo cierro como Cmd+Q. Para \
                 forzar, cámbialo a «forzar» en config.toml."
                    .to_string(),
            ),
            (Self::CloseApps | Self::Force, _) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_three_values() {
        assert_eq!(
            Permission::from_config_value("mirar"),
            Some(Permission::Look)
        );
        assert_eq!(
            Permission::from_config_value(" cerrar-apps "),
            Some(Permission::CloseApps)
        );
        assert_eq!(
            Permission::from_config_value("forzar"),
            Some(Permission::Force)
        );
        assert_eq!(Permission::from_config_value("todo"), None);
    }

    #[test]
    fn looking_never_closes_and_closing_never_forces() {
        let refused = Permission::Look
            .check_close(false)
            .err()
            .unwrap_or_default();
        assert!(
            refused.starts_with("No tengo permiso: cámbialo en config.toml"),
            "{refused}"
        );
        assert!(Permission::CloseApps.check_close(false).is_ok());
        assert!(Permission::CloseApps.check_close(true).is_err());
        assert!(Permission::Force.check_close(true).is_ok());
    }
}
