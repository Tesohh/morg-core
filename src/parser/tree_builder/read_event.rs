use std::ops::Range;

use crate::parser::{Kind, TreeBuilder};
use pulldown_cmark::{Tag, TagEnd};

impl<'a> TreeBuilder<'a> {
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

            // TEMP: THIS LIST IS NOT COMPREHENSIVE
            pulldown_cmark::Event::Text(_)
            | pulldown_cmark::Event::Start(Tag::Strong)
            | pulldown_cmark::Event::Start(Tag::Emphasis)
            | pulldown_cmark::Event::Start(Tag::Strikethrough)
            | pulldown_cmark::Event::Start(Tag::Superscript)
            | pulldown_cmark::Event::Start(Tag::Subscript) => {
                self.push_node_to_top(Kind::Generic, range);
            }
            _ => {}
        }
    }
}
