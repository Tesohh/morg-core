use morg::parser::{Arena, Kind, NodeId, TreeBuilder};

fn parse<'doc>(text: &'doc str) -> Arena<'doc> {
    let mut tb = TreeBuilder::new(Arena::new(text));
    for (event, range) in pulldown_cmark::Parser::new(text).into_offset_iter() {
        tb.read_event(event, range);
    }
    tb.finish()
}

/// Compact form of a list of nodes, for example `H1[a H2[b]]`
fn shape(arena: &Arena<'_>, nodes: &[NodeId]) -> String {
    let shapes: Vec<String> = nodes
        .iter()
        .map(|id| {
            let node = arena.nodes.get(id).unwrap();
            match &node.kind {
                Kind::Document => format!("Document[{}]", shape(arena, &node.children)),
                Kind::Heading { level } => {
                    format!("H{level}[{}]", shape(arena, &node.children))
                }
                Kind::HeadingTitle => format!("HeadingTitle[{}]", shape(arena, &node.children)),
                Kind::Block => format!("Block[{}]", shape(arena, &node.children)),
                Kind::Generic => format!("Generic[{}]", shape(arena, &node.children)),
            }
        })
        .collect();
    shapes.join(" ")
}

fn assert_shape(text: &str, expected: &str) {
    let arena = parse(text);
    let root = arena.root().unwrap();
    assert_eq!(shape(&arena, &root.children), expected, "input: {text:?}");
}

#[test]
fn empty_document() {
    assert_shape("", "");
}

#[test]
fn text_before_first_heading() {
    assert_shape("x\n\n# a\n", "Generic[] H1[HeadingTitle[Generic[]]]");
}

#[test]
fn nested_headings() {
    assert_shape(
        "# a\n## b\n### c\n",
        "H1[HeadingTitle[Generic[]] H2[HeadingTitle[Generic[]] H3[HeadingTitle[Generic[]]]]]",
    );
}

#[test]
fn sibling_top_level_headings() {
    assert_shape(
        "# a\n# b\n",
        "H1[HeadingTitle[Generic[]]] H1[HeadingTitle[Generic[]]]",
    );
}

#[test]
fn sibling_subheadings() {
    assert_shape(
        "# a\n## b\n## c\n",
        "H1[HeadingTitle[Generic[]] H2[HeadingTitle[Generic[]]] H2[HeadingTitle[Generic[]]]]",
    );
}

#[test]
fn return_to_intermediate_level() {
    assert_shape(
        "# a\n### b\n## c\n",
        "H1[HeadingTitle[Generic[]] H3[HeadingTitle[Generic[]]] H2[HeadingTitle[Generic[]]]]",
    );
}

#[test]
fn document_without_h1() {
    assert_shape(
        "## a\n### b\n",
        "H2[HeadingTitle[Generic[]] H3[HeadingTitle[Generic[]]]]",
    );
}

#[test]
fn higher_level_after_lower_level() {
    assert_shape(
        "## a\n# b\n",
        "H2[HeadingTitle[Generic[]]] H1[HeadingTitle[Generic[]]]",
    );
}

#[test]
fn close_many_levels_at_once() {
    assert_shape(
        "# a\n## b\n### c\n# d\n",
        "H1[HeadingTitle[Generic[]] H2[HeadingTitle[Generic[]] H3[HeadingTitle[Generic[]]]]] H1[HeadingTitle[Generic[]]]",
    );
}

#[test]
fn document_range_covers_input() {
    let text = "# a\n\nbody\n";
    let arena = parse(text);
    assert_eq!(arena.root().unwrap().range, 0..text.len());
}
