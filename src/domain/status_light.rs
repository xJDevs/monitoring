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
    /// «Google Chrome usa 3,2 GB».
    pub fn culprit_phrase(&self) -> Option<String> {
        self.culprit
            .as_ref()
            .map(|culprit| format!("{} usa {}", culprit.app_name, culprit.usage))
    }
}
