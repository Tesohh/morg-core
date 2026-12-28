use std::{fmt::Debug, ops::Range};

use crate::parser::{NodeId, tree::Arena};

#[derive(Clone)]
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

#[derive(Debug)]
pub struct Node {
    pub kind: Kind,
    pub range: Range<usize>,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

impl Node {
    /// makes a new, childless, id-less node
    pub fn new(kind: Kind, range: Range<usize>, parent: Option<NodeId>) -> Self {
        Self {
            kind,
            range,
            parent,
            children: vec![],
        }
    }

    pub fn pretty_print_to(&self, f: &mut impl std::fmt::Write, arena: &Arena) -> std::fmt::Result {
        self.pretty_print_impl(f, arena, 0)
    }

    fn pretty_print_impl(
        &self,
        f: &mut impl std::fmt::Write,
        arena: &Arena,
        level: usize,
    ) -> std::fmt::Result {
        let indent = "   ".repeat(level);
        write!(
            f,
            "{}{:?} @{}..{}",
            indent, self.kind, self.range.start, self.range.end
        )?;

        if !self.children.is_empty() {
            write!(f, " [")?;
            writeln!(f)?;
            for c in self.children.iter().filter_map(|id| arena.nodes.get(id)) {
                c.pretty_print_impl(f, arena, level + 1)?;
            }
            write!(f, "{}]", indent)?;
        }

        writeln!(f)?;
        Ok(())
    }
}
