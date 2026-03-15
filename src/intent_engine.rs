use crate::node::CognitiveNode;

#[derive(Debug, Clone)]
pub struct IntentVector {
    pub levels: [u8; 8],
    pub context_tags: Vec<String>,
    pub confidence: f32,
}

pub struct IntentEngine {
    ontology_weights: [f32; 10],
}

impl IntentEngine {
    pub fn new() -> Self {
        Self {
            ontology_weights: [0.7, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3],
        }
    }
    
    pub fn parse_command(&self, command: &str) -> IntentVector {
        let mut levels = [0u8; 8];
        // Use command parameter to avoid warning
        if command.len() > 0 {
            levels[0] = 4; // Set default level for algorithms
        }
        
        IntentVector {
            levels,
            context_tags: vec![],
            confidence: 0.8,
        }
    }
    
    pub fn match_node(&self, node: &CognitiveNode, intent: &IntentVector) -> f32 {
        let mut score = 0.0;
        for i in 0..node.intent_count as usize {
            let level = node.intent_levels[i] as usize;
            if level < 10 {
                for j in 0..intent.levels.len() {
                    if intent.levels[j] as usize == level {
                        score += self.ontology_weights[level];
                    } else if (level as i32 - intent.levels[j] as i32).abs() == 1 {
                        score += self.ontology_weights[level] * 0.3;
                    }
                }
            }
        }
        score.min(1.0)
    }
}
