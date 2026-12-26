use std::{collections::HashMap, fmt::Debug};

use crate::parser::{
    NodeId,
    node::{Kind, Node},
};

/// the arena holds all nodes which are referenced by ID in the nodes
pub struct Arena<'doc> {
    pub nodes: HashMap<NodeId, Node<'doc>>,
    next_id: usize,
}

impl<'doc> Debug for Arena<'doc> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.root() {
            Some(root) => root.pretty_print_to(f, self),
            None => write!(f, "ERROR (no root)"),
        }
    }
}

impl<'doc> Arena<'doc> {
    /// initializes an arena with the root already in it
    pub fn new(doc_len: usize) -> Self {
        Self {
            nodes: HashMap::from([(0, Node::new(Kind::Document, 0..doc_len, None))]),
            next_id: 1,
        }
    }

    /// adds a node to the arena, assigns an id to it and returns the ID
    pub fn add(&mut self, node: Node<'doc>) -> usize {
        self.nodes.insert(self.next_id, node);
        self.next_id += 1;
        self.next_id - 1
    }

    pub fn root(&self) -> Option<&Node<'doc>> {
        self.nodes.get(&0)
    }
}
