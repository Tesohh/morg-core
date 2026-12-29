use std::fmt::Debug;

#[derive(Clone, PartialEq, Eq)]
pub enum Kind {
    Document,
    Heading { level: usize },
    HeadingTitle,
    Generic,
}

impl Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Document => write!(f, "Document"),
            Self::Heading { level } => write!(f, "H{level}"),
            Self::HeadingTitle => write!(f, "HeadingTitle"),
            Self::Generic => write!(f, "Generic"),
        }
    }
}
