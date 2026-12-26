# Rusty parser
## Pipeline
Markdown --> `pulldown-cmark` --> event stream --> custom `TreeBuilder` --> morg AST
## event stream + Stack thing (TreeBuilder)
<!-- `pulldown-cmark` gives an event stream like this -->
take this example text:
```markdown
# TODO Write *parser*
> effort: 2h

- [x] one
```

`pulldown-cmark` makes an event stream like (indentation is only to help the reader)
```
0..22  Start(Heading { level: H1, .. })
2..13    Text("TODO Write ")
13..21   Start(Emphasis)
14..20     Text("parser")
13..21   End(Emphasis)
0..22  End(Heading(H1))
22..35 Start(BlockQuote(None))
24..35   Start(Paragraph)
24..34     Text("effort: 2h")
24..35   End(Paragraph)
22..35 End(BlockQuote(None))
36..46 Start(List(None))
36..46   Start(Item)
38..41     TaskListMarker(true)
42..45     Text("one")
36..46   End(Item)
36..46 End(List(false))
```

An algorithm to turn it into the tree we need may work something like this:
```rust
struct Node {
    kind: Kind,
    range: (usize, usize),
    children: Vec<Node>
}
enum Kind {
    Heading(u8),
    Properties(HashMap<String, String>),
    Generic(String),
    // ...
}

/*
for each event: if it's the start of the heading, start a new stack frame


*/

```
