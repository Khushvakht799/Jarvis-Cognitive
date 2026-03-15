use crate::core::graph_manager::GraphManager;

pub struct AlgorithmGenerator {
    graph: GraphManager,
}

impl AlgorithmGenerator {
    pub fn new(graph: GraphManager) -> Self {
        Self { graph }
    }
    
    pub fn generate(&self, intent: &str) -> Vec<String> {
        println!("🧠 Генерирую алгоритм для: {}", intent);
        
        // Используем graph, чтобы убрать предупреждение
        let _ = &self.graph;
        
        vec![
            "1. Анализ входных данных".to_string(),
            "2. Поиск в графовой базе".to_string(),
            "3. Построение цепочки действий".to_string(),
            "4. Выполнение через Executor".to_string(),
        ]
    }
}
