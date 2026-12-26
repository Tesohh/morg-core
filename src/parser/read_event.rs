use std::ops::Range;

use pulldown_cmark::Tag;

use crate::parser::{
    NodeId,
    node::{Kind, Node},
    tree::Arena,
};

pub struct TreeBuilder<'a> {
    arena: Arena<'a>,
    hstack: Vec<NodeId>,
}

impl<'a> TreeBuilder<'a> {
    /// moves arena into the TreeBuilder, call finish to get it out
    pub fn new(arena: Arena<'a>) -> Self {
        Self {
            arena,
            hstack: vec![],
        }
    }

    fn node_level(node: &Node) -> usize {
        match node.kind {
            Kind::Document => 0,
            Kind::Heading { level } => level,
            _ => unreachable!("note is not document or heading"),
        }
    }

    fn level_of(&self, id: NodeId) -> Option<usize> {
        Some(TreeBuilder::node_level(self.arena.nodes.get(&id)?))
    }

    fn top_id(&self) -> usize {
        self.hstack.last().copied().unwrap_or(0)
    }

    pub fn push_node_to_top(&mut self, kind: Kind<'a>, range: Range<usize>) -> NodeId {
        let node = Node::new(kind, range, Some(self.top_id()));
        let node_id = self.arena.add(node);
        self.arena
            .nodes
            .entry(self.top_id())
            .and_modify(|n| n.children.push(node_id));
        node_id
    }

    pub fn read_event(&mut self, event: pulldown_cmark::Event<'a>, range: Range<usize>) {
        // headings:
        //   this.level > top.level: add this as child of top
        //   this.level = top.level: add as sibling (child of parent) of top
        //   this.level < top.level: add as aunt (sibling of parent) of top
        // non headings:
        //   add this as child of top

        match event {
            pulldown_cmark::Event::Start(Tag::Heading {
                level,
                id: _,
                classes: _,
                attrs: _,
            }) => {
                let level = level as usize;
                while self.level_of(self.top_id()) >= Some(level) {
                    self.hstack.pop();
                }
                // pop elements until top is (what would be) my parent aka. the first node at level-1
                // this.level > top.level --> this does nothing
                // this.level = top.level --> pop 1
                // this.level = top.level --> pop all headings with level >= this

                let node_id = self.push_node_to_top(Kind::Heading { level }, range);
                self.hstack.push(node_id);
            }
            pulldown_cmark::Event::Text(cow_str) => {
                self.push_node_to_top(Kind::Generic(cow_str), range);
            }
            _ => {}
        }
    }

    /// consumes the TreeBuilder and returns the inner arena
    pub fn finish(self) -> Arena<'a> {
        self.arena
    }
}
