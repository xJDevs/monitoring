//! The three layouts of the design round, switched with `1`, `2` and `3` or a click in the footer.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutChoice {
    /// The status light big on top, the list below.
    Banner,
    /// The list on the left, the Mac and the explanation fixed on the right.
    Split,
    /// The five heaviest as cards, the rest as a list.
    Cards,
}

impl LayoutChoice {
    pub const ALL: [Self; 3] = [Self::Banner, Self::Split, Self::Cards];

    /// `--layout 2` or the key `2`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.key().to_string() == key)
    }

    pub fn key(self) -> char {
        match self {
            Self::Banner => '1',
            Self::Split => '2',
            Self::Cards => '3',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Banner => "Semáforo",
            Self::Split => "Lista",
            Self::Cards => "Tarjetas",
        }
    }
}
