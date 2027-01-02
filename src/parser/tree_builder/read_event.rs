use std::ops::Range;

use crate::parser::{Kind, TreeBuilder};
use pulldown_cmark::{Tag, TagEnd};

impl<'a> TreeBuilder<'a> {
    pub fn read_event(&mut self, event: pulldown_cmark::Event<'a>, range: Range<usize>) {
        match event {
            pulldown_cmark::Event::Start(Tag::Heading { level, .. })
                if self.block_stack.is_empty() =>
            {
                let level = level.get();
                while self.level_of(self.top_heading_id()) >= Some(level) {
                    self.heading_stack.pop();
                }
                // pop elements until top is (what would be) my parent aka. the first node at level-1
                // this.level > top.level --> this does nothing
                // this.level = top.level --> pop 1
                // this.level = top.level --> pop all headings with level >= this

                let node_id = self.push_node_to_top_heading(Kind::Heading { level }, range.clone());
                self.heading_stack.push(node_id);

                // hijack the stack so that the top is the HeadingTitle instead of the Heading until End event is read
                let node_id = self.push_node_to_top_heading(Kind::HeadingTitle, range);
                self.block_stack.push(node_id);
            }

            // WARN: we might need to parse lists specially later on if we want list-level operations
            // TODO: We need to parse the metadata blocks
            // TODO: We need to parse the quote blocks
            // TODO: We need to parse links
            // TODO: We need to parse task lists
            pulldown_cmark::Event::Start(Tag::Paragraph)
            | pulldown_cmark::Event::Start(Tag::CodeBlock(_))
            | pulldown_cmark::Event::Start(Tag::HtmlBlock)
            | pulldown_cmark::Event::Start(Tag::List(_))
            | pulldown_cmark::Event::Start(Tag::Item)
            | pulldown_cmark::Event::Start(Tag::Heading { .. })
            | pulldown_cmark::Event::Start(Tag::FootnoteDefinition(_))
            | pulldown_cmark::Event::Start(Tag::DefinitionList)
            | pulldown_cmark::Event::Start(Tag::DefinitionListTitle)
            | pulldown_cmark::Event::Start(Tag::DefinitionListDefinition)
            | pulldown_cmark::Event::Start(Tag::Table(_))
            | pulldown_cmark::Event::Start(Tag::TableHead)
            | pulldown_cmark::Event::Start(Tag::TableRow)
            | pulldown_cmark::Event::Start(Tag::TableCell) => {
                let node_id = self.push_node_to_top_block_or_heading(Kind::Block, range);
                self.block_stack.push(node_id);
            }

            pulldown_cmark::Event::Start(Tag::BlockQuote(_)) => {
                let node_id = self.push_node_to_top_block_or_heading(Kind::BlockQuote, range);
                self.block_stack.push(node_id);
            }

            pulldown_cmark::Event::Rule => {
                self.push_node_to_top_block_or_heading(Kind::Block, range);
            }

            // NOTE: the pop on heading end case is "magic"
            // it works for both cases of a heading:
            // - real heading: pops the HeadingTitle
            // - fake heading (nested in a block): pops the HeadingTitle
            pulldown_cmark::Event::End(TagEnd::Paragraph)
            | pulldown_cmark::Event::End(TagEnd::CodeBlock)
            | pulldown_cmark::Event::End(TagEnd::HtmlBlock)
            | pulldown_cmark::Event::End(TagEnd::BlockQuote(_))
            | pulldown_cmark::Event::End(TagEnd::List(_))
            | pulldown_cmark::Event::End(TagEnd::Item)
            | pulldown_cmark::Event::End(TagEnd::Heading(_))
            | pulldown_cmark::Event::End(TagEnd::FootnoteDefinition)
            | pulldown_cmark::Event::End(TagEnd::DefinitionList)
            | pulldown_cmark::Event::End(TagEnd::DefinitionListTitle)
            | pulldown_cmark::Event::End(TagEnd::DefinitionListDefinition)
            | pulldown_cmark::Event::End(TagEnd::Table)
            | pulldown_cmark::Event::End(TagEnd::TableHead)
            | pulldown_cmark::Event::End(TagEnd::TableRow)
            | pulldown_cmark::Event::End(TagEnd::TableCell) => {
                self.block_stack.pop();
            }

            // NOTE: we do not need the corresponding End events for these
            // as they do not do anything for us,
            // they would just get their range merged again and change nothign
            pulldown_cmark::Event::Text(_)
            | pulldown_cmark::Event::Code(_)
            | pulldown_cmark::Event::InlineMath(_)
            | pulldown_cmark::Event::DisplayMath(_)
            | pulldown_cmark::Event::InlineHtml(_)
            | pulldown_cmark::Event::FootnoteReference(_)
            | pulldown_cmark::Event::SoftBreak
            | pulldown_cmark::Event::HardBreak
            | pulldown_cmark::Event::Start(Tag::Strong)
            | pulldown_cmark::Event::Start(Tag::Emphasis)
            | pulldown_cmark::Event::Start(Tag::Strikethrough)
            | pulldown_cmark::Event::Start(Tag::Superscript)
            | pulldown_cmark::Event::Start(Tag::Subscript)
            | pulldown_cmark::Event::Start(Tag::Image { .. })
            | pulldown_cmark::Event::Html(_) => {
                self.push_node_to_top_block_or_heading(Kind::Generic, range);
            }
            _ => {}
        }
    }
}
