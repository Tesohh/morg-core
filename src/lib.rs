use std::ops::Range;

use pulldown_cmark::{Event, Tag};

#[derive(Debug, Clone)]
pub struct Node {
    kind: Kind,
    range: Range<usize>,
    children: Vec<Node>,
}

#[derive(Debug, Clone)]
pub enum Kind {
    Heading { level: usize },
    // TEMP: ...
    Generic(String), // TEMP: turn into a reference
}

#[derive(Debug, Clone)]
struct IncompleteHeading {
    level: usize,
    range: Range<usize>,
    children: Vec<Node>,
}

impl Into<Node> for IncompleteHeading {
    fn into(self) -> Node {
        Node {
            kind: Kind::Heading { level: self.level },
            range: self.range,
            children: self.children,
        }
    }
}

pub struct TreeBuilder {
    stack: Vec<IncompleteHeading>, // a stack of headings
    dump: Vec<Node>, // popped headings go here (they are complete and no more children will be pushed to it)
}

impl TreeBuilder {
    fn current_level(&self) -> usize {
        self.stack.last().map_or(0, |heading| heading.level)
    }

    pub fn new() -> Self {
        Self {
            stack: vec![],
            dump: vec![],
        }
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
                if level as usize > self.current_level() {
                    dbg!("HIGHER; DIRECT PUSH");
                    self.stack.push(IncompleteHeading {
                        level: level as usize,
                        range,
                        children: vec![],
                    });
                } else {
                    dbg!("LOWER; DUMP");
                    self.dump(level as usize);

                    self.stack.push(IncompleteHeading {
                        level: level as usize,
                        range,
                        children: vec![],
                    });
                }
            }
            _ => {
                dbg!("GENERIC");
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
                }
            }
        }
    }

    pub fn get_tree(&mut self) -> &Vec<Node> {
        while let Some(popped) = self.stack.pop() {
            self.dump.push(Node {
                kind: Kind::Heading {
                    level: popped.level,
                },
                range: popped.range,
                children: popped.children,
            });
        }

        &self.dump
    }
}

impl Default for TreeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
