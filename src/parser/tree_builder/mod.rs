mod operations;
mod read_event;

use crate::parser::{Arena, Kind, Node, NodeId};

pub struct TreeBuilder<'a> {
    arena: Arena<'a>,
    /// the heading stack dictates the org-style document structure
    heading_stack: Vec<NodeId>,
    /// the block stack dictates the structure within the current heading
    block_stack: Vec<NodeId>,
    last_inserted_id: NodeId,
}

impl<'a> TreeBuilder<'a> {
    /// moves arena into the TreeBuilder, call finish to get it out
    pub fn new(arena: Arena<'a>) -> Self {
        Self {
            arena,
            heading_stack: vec![],
            block_stack: vec![],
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

    fn top_heading_id(&self) -> usize {
        self.heading_stack.last().copied().unwrap_or(0)
    }

    fn top_block_id(&self) -> usize {
        self.block_stack.last().copied().unwrap_or(0)
    }

    /// consumes the TreeBuilder and returns the inner arena
    pub fn finish(self) -> Arena<'a> {
        self.arena
    }
}
