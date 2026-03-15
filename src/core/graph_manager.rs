use crate::node::{CognitiveNode, NodeId};
use std::collections::HashMap;

pub struct GraphManager {
    nodes: HashMap<NodeId, CognitiveNode>,
    semantic_index: HashMap<u64, Vec<NodeId>>,
    execution_index: HashMap<u64, Vec<NodeId>>,
    infra_index: HashMap<u64, Vec<NodeId>>,
}

impl GraphManager {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            semantic_index: HashMap::new(),
            execution_index: HashMap::new(),
            infra_index: HashMap::new(),
        }
    }
    
    pub fn add_node(&mut self, node: CognitiveNode) {
        let id = node.id;
        self.nodes.insert(id, node);
    }
    
    pub fn find_by_intent(&self, intent_level: u8) -> Vec<&CognitiveNode> {
        self.nodes.values()
            .filter(|n| n.intent_levels.contains(&intent_level))
            .collect()
    }
    
    // Используем индексы (чтобы убрать предупреждения)
    pub fn index_node(&mut self, node_id: NodeId, level: u64, graph_type: &str) {
        match graph_type {
            "semantic" => self.semantic_index.entry(level).or_default().push(node_id),
            "execution" => self.execution_index.entry(level).or_default().push(node_id),
            "infra" => self.infra_index.entry(level).or_default().push(node_id),
            _ => {}
        }
    }
    
    pub fn get_nodes_by_level(&self, level: u64, graph_type: &str) -> Vec<NodeId> {
        match graph_type {
            "semantic" => self.semantic_index.get(&level).cloned().unwrap_or_default(),
            "execution" => self.execution_index.get(&level).cloned().unwrap_or_default(),
            "infra" => self.infra_index.get(&level).cloned().unwrap_or_default(),
            _ => vec![],
        }
    }
}
