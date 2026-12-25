use std::io::Read;

use morg::parser::{
    node::{Kind, Node},
    read_event::TreeBuilder,
    tree::Arena,
};

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();

    let mut arena = Arena::new();
    arena.add(Node::new(Kind::Document, 0..text.len(), None));

    let mut tb = TreeBuilder::new(arena);

    for (event, range) in pulldown_cmark::Parser::new(&text).into_offset_iter() {
        tb.read_event(event, range);
    }

    dbg!(tb.finish());
}
