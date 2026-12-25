use std::collections::HashMap;

use crate::parser::{NodeId, node::Node};

/// the arena holds all nodes which are referenced by ID in the nodes
#[derive(Debug)]
pub struct Arena<'doc> {
    pub nodes: HashMap<NodeId, Node<'doc>>,
    next_id: usize,
}

impl<'doc> Arena<'doc> {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            next_id: 0,
        }
    }

    /// adds a node to the arena, assigns an id to it and returns the ID
    pub fn add(&mut self, node: Node<'doc>) -> usize {
        self.nodes.insert(self.next_id, node);
        self.next_id += 1;
        self.next_id - 1
    }
}
