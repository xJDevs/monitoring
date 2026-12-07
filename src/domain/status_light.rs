//! The status light: whether the Mac is fine or squeezed, in words, and which app is to blame.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "the demo is always yellow; phase 3 computes green and red from memory pressure"
)]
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

/// The app to blame and what it uses: «Google Chrome» and «3,2 GB».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Culprit {
    pub app_name: String,
    pub usage: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLight {
    pub level: StatusLevel,
    pub culprit: Option<Culprit>,
}

impl StatusLight {
    /// What to do now, in one line.
    pub fn advice(&self) -> String {
        match (&self.level, &self.culprit) {
            (StatusLevel::Fine, _) | (_, None) => "No tienes que hacer nada.".to_string(),
            (_, Some(culprit)) => format!(
                "Si la notas lenta, cierra las ventanas de {} que no estés usando.",
                culprit.app_name
            ),
        }
    }
}
