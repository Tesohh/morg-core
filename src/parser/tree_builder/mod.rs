mod operations;
mod read_event;

use crate::parser::{Arena, Kind, Node, NodeId};

pub struct TreeBuilder<'a> {
    arena: Arena<'a>,
    hstack: Vec<NodeId>,
    last_inserted_id: NodeId,
}

impl<'a> TreeBuilder<'a> {
    /// moves arena into the TreeBuilder, call finish to get it out
    pub fn new(arena: Arena<'a>) -> Self {
        Self {
            arena,
            hstack: vec![],
            last_inserted_id: 0,
        }
    }

    fn node_level(node: &Node) -> usize {
        match node.kind {
            Kind::Document => 0,
            Kind::Heading { level } => level,
            _ => unreachable!("node is not document or heading"),
        }
    }

    fn level_of(&self, id: NodeId) -> Option<usize> {
        Some(TreeBuilder::node_level(self.arena.nodes.get(&id)?))
    }

    fn top_id(&self) -> usize {
        self.hstack.last().copied().unwrap_or(0)
    }

    /// consumes the TreeBuilder and returns the inner arena
    pub fn finish(self) -> Arena<'a> {
        self.arena
    }
}
