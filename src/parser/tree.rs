use std::{collections::HashMap, fmt::Debug, ops::Range};

use crate::parser::{
    NodeId,
    node::{Kind, Node},
};

/// the arena holds all nodes which are referenced by ID in the nodes
pub struct Arena<'doc> {
    pub nodes: HashMap<NodeId, Node>,
    /// the document that ranges refer to
    document: &'doc str,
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
    pub fn new(doc: &'doc str) -> Self {
        Self {
            nodes: HashMap::from([(0, Node::new(Kind::Document, 0..doc.len(), None))]),
            document: doc,
            next_id: 1,
        }
    }

    /// adds a node to the arena as is, assigns an id to it and returns the ID
    pub fn register(&mut self, node: Node) -> NodeId {
        self.nodes.insert(self.next_id, node);
        self.next_id += 1;
        self.next_id - 1
    }

    /// creates a new orphaned node, adds it to the Arena and returns its ID
    pub fn create_orphan(&mut self, kind: Kind, range: Range<usize>) -> NodeId {
        let node = Node::new(kind, range, None);
        self.register(node)
    }

    /// adds node_id in the children of parent_id and sets node_id's parent to parent_id
    /// use only for nodes that have no parent yet
    pub fn attach_orphan(&mut self, node_id: NodeId, parent_id: NodeId) {
        self.nodes.entry(parent_id).and_modify(|n| {
            n.children.push(node_id);
        });
        self.nodes
            .entry(node_id)
            .and_modify(|n| n.parent = Some(parent_id));
    }

    pub fn root(&self) -> Option<&Node> {
        self.nodes.get(&0)
    }
}
