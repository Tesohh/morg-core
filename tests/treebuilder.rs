use morg::parser::{
    TreeBuilder,
    node::{Kind, Node},
};

fn parse(text: &str) -> Node {
    let mut tb = TreeBuilder::new(text.len());
    for (event, range) in pulldown_cmark::Parser::new(text).into_offset_iter() {
        tb.read(event, range);
    }
    tb.build()
}

/// Compact form of a list of nodes, for example `H1[a H2[b]]`
fn shape(nodes: &[Node]) -> String {
    let shapes: Vec<String> = nodes
        .iter()
        .map(|node| match &node.kind {
            Kind::Document => format!("Document[{}]", shape(&node.children)),
            Kind::Heading { level } => format!("H{level}[{}]", shape(&node.children)),
            Kind::Generic(text) => text.clone(),
        })
        .collect();
    shapes.join(" ")
}

fn assert_shape(text: &str, expected: &str) {
    assert_eq!(shape(&parse(text).children), expected, "input: {text:?}");
}

#[test]
fn empty_document() {
    assert_shape("", "");
}

#[test]
fn text_before_first_heading() {
    assert_shape("x\n\n# a\n", "x H1[a]");
}

#[test]
fn nested_headings() {
    assert_shape("# a\n## b\n### c\n", "H1[a H2[b H3[c]]]");
}

#[test]
fn sibling_top_level_headings() {
    assert_shape("# a\n# b\n", "H1[a] H1[b]");
}

#[test]
fn sibling_subheadings() {
    assert_shape("# a\n## b\n## c\n", "H1[a H2[b] H2[c]]");
}

#[test]
fn return_to_intermediate_level() {
    assert_shape("# a\n### b\n## c\n", "H1[a H3[b] H2[c]]");
}

#[test]
fn document_without_h1() {
    assert_shape("## a\n### b\n", "H2[a H3[b]]");
}

#[test]
fn higher_level_after_lower_level() {
    assert_shape("## a\n# b\n", "H2[a] H1[b]");
}

#[test]
fn close_many_levels_at_once() {
    assert_shape("# a\n## b\n### c\n# d\n", "H1[a H2[b H3[c]]] H1[d]");
}

#[test]
fn document_range_covers_input() {
    let text = "# a\n\nbody\n";
    assert_eq!(parse(text).range, 0..text.len());
}
