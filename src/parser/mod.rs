mod kind;
pub use kind::Kind;

mod node;
pub use node::Node;

mod range_union;

mod read_event;
pub use read_event::TreeBuilder;

mod tree;
pub use tree::Arena;

pub type NodeId = usize;
