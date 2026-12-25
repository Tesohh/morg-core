use std::{fmt::Debug, ops::Range};

use crate::parser::NodeId;

#[derive(Clone)]
pub enum Kind<'a> {
    Document,
    Heading { level: usize },
    Generic(&'a str),
}

impl Debug for Kind<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Document => write!(f, "Document"),
            Self::Heading { level } => write!(f, "H{level}"),
            Self::Generic(text) => write!(f, "\"{text}\""),
        }
    }
}

#[derive(Debug)]
pub struct Node<'doc> {
    pub kind: Kind<'doc>,
    pub range: Range<usize>,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

impl<'doc> Node<'doc> {
    /// makes a new, childless, id-less node
    pub fn new(kind: Kind<'doc>, range: Range<usize>, parent: Option<NodeId>) -> Self {
        Self {
            kind,
            range,
            parent,
            children: vec![],
        }
    }
}
