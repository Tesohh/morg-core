use std::ops::Range;

use crate::parser::{Kind, NodeId, TreeBuilder, range_union::RangeUnionExt};

impl<'a> TreeBuilder<'a> {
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

    fn push_to_top_something(
        &mut self,
        kind: Kind,
        range: Range<usize>,
        parent_id: NodeId,
    ) -> NodeId {
        if let Some(node_id) = self.try_union_generic(&kind, &range) {
            return node_id;
        };

        let node_id = self.arena.create_orphan(kind, range);
        self.arena.attach_orphan(node_id, parent_id);
        self.last_inserted_id = node_id;
        node_id
    }

    pub(super) fn push_node_to_top_heading(&mut self, kind: Kind, range: Range<usize>) -> NodeId {
        self.push_to_top_something(kind, range, self.top_heading_id())
    }

    pub(super) fn push_node_to_top_block(&mut self, kind: Kind, range: Range<usize>) -> NodeId {
        self.push_to_top_something(kind, range, self.top_block_id())
    }

    pub(super) fn push_node_to_top_block_or_heading(
        &mut self,
        kind: Kind,
        range: Range<usize>,
    ) -> NodeId {
        if self.block_stack.is_empty() {
            self.push_node_to_top_heading(kind, range)
        } else {
            self.push_node_to_top_block(kind, range)
        }
    }
}
