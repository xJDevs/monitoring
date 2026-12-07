//! The status light (spec A): whether the Mac is fine or squeezed, in words, which row is to blame
//! and what to do about it.

use super::{
    app_group::{AppGroup, AppKind},
    format::{format_bytes, format_percent},
};

/// What macOS measures (`kern.memorystatus_vm_pressure_level`): 1 normal, 2 warning, 4 critical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "la demo usa solo Warning; la fase 4 lee las tres de sysctl"
    )
)]
pub enum MemoryPressure {
    Normal,
    Warning,
    Critical,
}

impl MemoryPressure {
    /// `None` for a value macOS does not document.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "la fase 4 lo llama con lo que lee de sysctl")
    )]
    pub fn from_sysctl_level(level: u32) -> Option<Self> {
        match level {
            1 => Some(Self::Normal),
            2 => Some(Self::Warning),
            4 => Some(Self::Critical),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLevel {
    Fine,
    Tight,
    Squeezed,
}

impl StatusLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fine => "Todo bien",
            Self::Tight => "Se está apretando",
            Self::Squeezed => "La Mac está apretada",
        }
    }

    /// What the level means, for someone who does not know what memory pressure is.
    pub fn meaning(self) -> &'static str {
        match self {
            Self::Fine => "Tu Mac tiene memoria de sobra.",
            Self::Tight => {
                "La memoria se está llenando y macOS empezó a usar el disco, que es más lento."
            }
            Self::Squeezed => {
                "No queda memoria libre: la Mac va lenta porque trabaja con el disco."
            }
        }
    }
}

/// The row to blame and what it uses: «Google Chrome» and «3,2 GB».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Culprit {
    pub app_name: String,
    pub usage: String,
    pub kind: AppKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLight {
    pub level: StatusLevel,
    pub culprit: Option<Culprit>,
}

impl StatusLight {
    /// What to do now, in one line: it depends on what the culprit is.
    pub fn advice(&self) -> String {
        let culprit = match (&self.level, &self.culprit) {
            (StatusLevel::Fine, _) | (_, None) => return "No tienes que hacer nada.".to_string(),
            (_, Some(culprit)) => culprit,
        };
        match &culprit.kind {
            AppKind::Project { project, .. } => {
                format!("Si la notas lenta, cierra las sesiones de {project} que no estés usando.")
            }
            AppKind::Ownerless { .. } => {
                format!("{}: nadie lo está usando, ciérralo.", culprit.app_name)
            }
            _ => format!(
                "Si la notas lenta, cierra las ventanas de {} que no estés usando.",
                culprit.app_name
            ),
        }
    }
}

/// The color comes from memory pressure, not from used memory. A processor above 85 % for more
/// than 10 seconds (`is_cpu_sustained_high`) makes it yellow even when memory is green. The culprit
/// is the heaviest row in what caused it, never «Sistema».
pub fn status_light(
    pressure: MemoryPressure,
    is_cpu_sustained_high: bool,
    apps: &[AppGroup],
) -> StatusLight {
    let level = match (pressure, is_cpu_sustained_high) {
        (MemoryPressure::Critical, _) => StatusLevel::Squeezed,
        (MemoryPressure::Warning, _) | (MemoryPressure::Normal, true) => StatusLevel::Tight,
        (MemoryPressure::Normal, false) => StatusLevel::Fine,
    };
    let culprit = match (level, pressure) {
        (StatusLevel::Fine, _) => None,
        (_, MemoryPressure::Normal) => heaviest_by_cpu(apps),
        _ => heaviest_by_memory(apps),
    };
    StatusLight { level, culprit }
}

fn heaviest_by_memory(apps: &[AppGroup]) -> Option<Culprit> {
    closable(apps)
        .max_by_key(|app| app.memory_bytes())
        .map(|app| culprit(app, format_bytes(app.memory_bytes())))
}

fn heaviest_by_cpu(apps: &[AppGroup]) -> Option<Culprit> {
    closable(apps)
        .max_by(|left, right| left.cpu_percent().total_cmp(&right.cpu_percent()))
        .map(|app| {
            culprit(
                app,
                format!("{} de procesador", format_percent(app.cpu_percent())),
            )
        })
}

fn closable(apps: &[AppGroup]) -> impl Iterator<Item = &AppGroup> {
    apps.iter().filter(|app| app.kind != AppKind::System)
}

fn culprit(app: &AppGroup, usage: String) -> Culprit {
    Culprit {
        app_name: app.name.clone(),
        usage,
        kind: app.kind.clone(),
    }
}
