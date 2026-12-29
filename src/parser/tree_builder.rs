use std::ops::Range;

use pulldown_cmark::{Tag, TagEnd};

use crate::parser::{Arena, Kind, Node, NodeId, range_union::RangeUnionExt};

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

    fn try_union_generic(&mut self, kind: &Kind, range: &Range<usize>) -> Option<NodeId> {
        if kind == &Kind::Generic {
            // take the last inserted id
            let last = self.arena.nodes.get_mut(&self.last_inserted_id);

            // if it is also generic, and ranges overlap: merge
            if let Some(last) = last
                && last.kind == Kind::Generic
                && let Some(merged) = last.range.merge(range)
            {
                last.range = merged;
                return Some(self.last_inserted_id);
            }
        }

        // (otherwise this will attach a new node in push_node_to_top)
        None
    }

    fn push_node_to_top(&mut self, kind: Kind, range: Range<usize>) -> NodeId {
        if let Some(node_id) = self.try_union_generic(&kind, &range) {
            return node_id;
        };

        let node_id = self.arena.create_orphan(kind, range);
        self.arena.attach_orphan(node_id, self.top_id());
        self.last_inserted_id = node_id;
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
            pulldown_cmark::Event::Text(_) => {
                self.push_node_to_top(Kind::Generic, range);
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
