mod kind;
pub use kind::Kind;

mod node;
pub use node::Node;

mod range_union;

mod tree_builder;
pub use tree_builder::TreeBuilder;

mod tree;
pub use tree::Arena;

pub type NodeId = usize;
