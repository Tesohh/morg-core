use std::io::Read;

use morg::parser::TreeBuilder;

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();

    let mut tb = TreeBuilder::new(text.len());

    for (event, range) in pulldown_cmark::Parser::new(&text).into_offset_iter() {
        tb.read(event, range);
    }

    dbg!(tb.build());
}
