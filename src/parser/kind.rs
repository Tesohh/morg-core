use std::fmt::Debug;

#[derive(Clone, PartialEq, Eq)]
pub enum Kind {
    Document,
    Heading { level: usize },
    HeadingTitle,
    BlockQuote,
    Block,
    Generic,
}

impl Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Document => write!(f, "Document"),
            Self::Heading { level } => write!(f, "H{level}"),
            Self::HeadingTitle => write!(f, "HeadingTitle"),
            Self::BlockQuote => write!(f, "BlockQuote"),
            Self::Block => write!(f, "Block"),
            Self::Generic => write!(f, "Generic"),
        }
    }
}
