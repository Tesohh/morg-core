use std::io::Read;

use morg::parser::{read_event::TreeBuilder, tree::Arena};
use pulldown_cmark::Options;

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();

    let mut tb = TreeBuilder::new(Arena::new(text.len()));

    for (event, range) in pulldown_cmark::Parser::new_ext(
        &text,
        Options::ENABLE_TASKLISTS
            | Options::ENABLE_WIKILINKS
            | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS,
    )
    .into_offset_iter()
    {
        tb.read_event(event, range);
    }

    dbg!(tb.finish());
}
