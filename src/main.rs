use std::io::Read;

use morg::parser::{read_event::TreeBuilder, tree::Arena};

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();

    let mut tb = TreeBuilder::new(Arena::new(text.len()));

    for (event, range) in pulldown_cmark::Parser::new(&text).into_offset_iter() {
        tb.read_event(event, range);
    }

    let arena = tb.finish();
    arena.root().map(|r| r.pretty_print(&arena));
}
