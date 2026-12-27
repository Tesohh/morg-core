# Pipeline
The parser (which is not really a parser: it's just processing over `pulldown_cmark` events):
- takes a stream of `pulldown_cmark::Event`s
- give each event to a `TreeBuilder`
- `TreeBuilder` builds a hierarchical representation of the document
- call `.finish` on the `TreeBuilder` to get a finished `Arena`

## Modified pulldown_cmark
The CommonMark spec does not let headings more than 6 levels deep.
It's unlikely that you ever go more than 6 levels, but I'd rather you be able to do it than be limited by some arbitrary rule.
So we use a [fork](https://github.com/Tesohh/pulldown-cmark/tree/deep-headings)

# Arena
- The `Arena` holds a `HashMap` of all `Node`s. 
- Think of it as being a flat list of all `Node`s, where each has an associated ID.
- Each `Node` holds its parent ID (except for the root, which has `None`) and a list of children IDs.
- The root is always id 0. 
    - Technically you could store multiple "roots" in a single `Arena`
    - Technically technically you could store multiple disjoint trees in one `Arena`
