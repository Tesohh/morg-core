use std::ops::Range;

use pulldown_cmark::{Event, Tag};

use crate::parser::node::{Kind, Node};

pub struct TreeBuilder {
    document_len: usize,
    top_level: Vec<Node>,
    stack: Vec<IncompleteHeading>, // a stack of headings
    dump: Vec<Node>, // popped headings go here (they are complete and no more children will be pushed to it)
}

impl TreeBuilder {
    pub fn new(document_len: usize) -> Self {
        Self {
            document_len,
            top_level: vec![],
            stack: vec![],
            dump: vec![],
        }
    }

    fn current_level(&self) -> usize {
        self.stack.last().map_or(0, |heading| heading.level)
    }

    fn dump(&mut self, target_lvl: usize) {
        // - while there is stuff in the stack:
        //   - pop from the stack
        //   - is popped.level > level?
        //     - then add this as child of the next stack element
        //   - otherwise (popped.level <= level)
        //     - push to dump
        //     - break loop

        let mut orphan: Option<Node> = None;
        while let Some(mut popped) = self.stack.pop() {
            popped.children.extend(orphan.take()); // take moves the value out of a Option

            if popped.level > target_lvl {
                orphan = Some(popped.into());
            } else {
                self.dump.push(popped.into());
                break;
            }
        }
    }

    pub fn read(&mut self, event: pulldown_cmark::Event, range: Range<usize>) {
        match event {
            Event::Start(Tag::Heading {
                level,
                id: _,
                classes: _,
                attrs: _,
            }) => {
                if level as usize <= self.current_level() {
                    self.dump(level as usize);
                }

                self.stack
                    .push(IncompleteHeading::new(level as usize, range));
            }
            _ => {
                // TEMP: push generic
                let node = match event {
                    Event::Text(cow_str) => Some(Node {
                        kind: Kind::Generic(cow_str.into_string()),
                        range,
                        children: vec![],
                    }),
                    _ => None,
                };

                if let Some(heading) = self.stack.last_mut() {
                    heading.children.extend(node)
                } else {
                    self.top_level.extend(node);
                }
            }
        }
    }

    /// consumes the TreeBuilder
    pub fn build(mut self) -> Node {
        self.dump(1);
        self.top_level.append(&mut self.dump);
        Node {
            kind: Kind::Document,
            range: 0..self.document_len,
            children: self.top_level,
        }
    }
}

#[derive(Debug, Clone)]
struct IncompleteHeading {
    level: usize,
    range: Range<usize>,
    children: Vec<Node>,
}

impl IncompleteHeading {
    pub fn new(level: usize, range: Range<usize>) -> Self {
        Self {
            level,
            range,
            children: vec![],
        }
    }
}

impl From<IncompleteHeading> for Node {
    fn from(val: IncompleteHeading) -> Self {
        Node {
            kind: Kind::Heading { level: val.level },
            range: val.range,
            children: val.children,
        }
    }
}
