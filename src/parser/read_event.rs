use std::ops::Range;

use pulldown_cmark::{Tag, TagEnd};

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
        let node_id = self.arena.create_orphan(kind, range);
        self.arena.attach_orphan(node_id, self.top_id());
        node_id
    }

    pub fn read_event(&mut self, event: pulldown_cmark::Event<'a>, range: Range<usize>) {
        match event {
            pulldown_cmark::Event::Start(Tag::Heading {
                level,
                id: _,
                classes: _,
                attrs: _,
            }) => {
                let level = level.get();
                while self.level_of(self.top_id()) >= Some(level) {
                    self.hstack.pop();
                }
                // pop elements until top is (what would be) my parent aka. the first node at level-1
                // this.level > top.level --> this does nothing
                // this.level = top.level --> pop 1
                // this.level = top.level --> pop all headings with level >= this

                let node_id = self.push_node_to_top(Kind::Heading { level }, range.clone());
                self.hstack.push(node_id);

                // hijack the stack so that the top is the HeadingTitle instead of the Heading until End event is read
                let node_id = self.push_node_to_top(Kind::HeadingTitle, range);
                self.hstack.push(node_id);
            }
            pulldown_cmark::Event::End(TagEnd::Heading(_)) => {
                self.hstack.pop();
            }
            pulldown_cmark::Event::Text(cow_str) => {
                self.push_node_to_top(Kind::Generic(cow_str), range);
            }
            _ => {} // pulldown_cmark::Event::Code(cow_str) => todo!(),
                    // pulldown_cmark::Event::InlineMath(cow_str) => todo!(),
                    // pulldown_cmark::Event::DisplayMath(cow_str) => todo!(),
                    // pulldown_cmark::Event::Html(cow_str) => todo!(),
                    // pulldown_cmark::Event::InlineHtml(cow_str) => todo!(),
                    // pulldown_cmark::Event::FootnoteReference(cow_str) => todo!(),
                    // pulldown_cmark::Event::SoftBreak => todo!(),
                    // pulldown_cmark::Event::HardBreak => todo!(),
                    // pulldown_cmark::Event::Rule => todo!(),
                    // pulldown_cmark::Event::TaskListMarker(_) => todo!(),
        }
    }

    /// consumes the TreeBuilder and returns the inner arena
    pub fn finish(self) -> Arena<'a> {
        self.arena
    }
}
