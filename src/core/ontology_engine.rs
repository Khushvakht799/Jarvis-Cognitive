pub struct OntologyEngine {
    levels: [&'static str; 10],
}

impl OntologyEngine {
    pub fn new() -> Self {
        Self {
            levels: [
                "Logic", "Structure", "Language", "Modules", "Algorithms",
                "Technologies", "Organization", "Data", "Interpretation", "Orchestration"
            ],
        }
    }
    
    pub fn get_level_name(&self, level: usize) -> &'static str {
        if level < 10 { self.levels[level] } else { "Unknown" }
    }
    
    pub fn map_intent(&self, intent: &str) -> Vec<u8> {
        let mut levels = Vec::new();
        if intent.contains("логик") || intent.contains("logic") {
            levels.push(0);
        }
        if intent.contains("структур") || intent.contains("structure") {
            levels.push(1);
        }
        if intent.contains("алгоритм") || intent.contains("algorithm") {
            levels.push(4);
        }
        if levels.is_empty() {
            levels.push(4); // Algorithms by default
        }
        levels
    }
}
