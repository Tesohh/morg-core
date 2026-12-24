use std::{fmt::Debug, ops::Range};

#[derive(Clone)]
pub struct Node {
    pub kind: Kind,
    pub range: Range<usize>,
    pub children: Vec<Node>,
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Node ({:?}) @({}..{})",
            self.kind, self.range.start, self.range.end
        )?;
        if !self.children.is_empty() {
            write!(f, " {:#?}", self.children)?;
        }
        Ok(())
    }
}

#[derive(Clone)]
pub enum Kind {
    Document,
    Heading { level: usize },
    // TEMP: ...
    Generic(String), // TEMP: turn into a reference
}

impl Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Document => write!(f, "Document"),
            Self::Heading { level } => write!(f, "H{level}"),
            Self::Generic(text) => write!(f, "\"{text}\""),
        }
    }
}
