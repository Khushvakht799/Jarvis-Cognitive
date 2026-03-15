use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct NodeId(pub u64);

impl NodeId {
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        NodeId(COUNTER.fetch_add(1, Ordering::Relaxed))
    }
}

#[repr(u8)]
pub enum NodeType {
    Concept = 0,
    Intent = 1,
    Result = 2,
    Action = 3,
    Chain = 4,
    Bytecode = 5,
    Package = 6,
    Daemon = 7,
    Path = 8,
    Registry = 9,
}

#[repr(C)]
pub struct CognitiveNode {
    pub id: NodeId,
    pub node_type: NodeType,
    pub graph_mask: u8,
    pub intent_levels: [u8; 8],
    pub intent_count: u8,
    pub confidence: f32,
    pub data: [u8; 64],
    pub edges: [NodeId; 16],
    pub edge_count: u8,
}

impl CognitiveNode {
    pub fn size() -> usize {
        std::mem::size_of::<CognitiveNode>()
    }
}
