use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub id: u32,
    pub verb: String,
    pub category: String,
    pub description: String,
    pub examples: Vec<String>,
    pub synonyms: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandDatabase {
    pub commands: Vec<Command>,
    pub categories: Vec<String>,
    pub version: String,
    #[serde(skip)]  // Это поле не должно сериализоваться в JSON
    pub verb_index: HashMap<String, u32>,
}

impl CommandDatabase {
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let mut db: CommandDatabase = serde_json::from_str(&content)?;
        
        // Строим индекс для быстрого поиска
        for cmd in &db.commands {
            db.verb_index.insert(cmd.verb.clone(), cmd.id);
            for syn in &cmd.synonyms {
                db.verb_index.insert(syn.clone(), cmd.id);
            }
        }
        
        Ok(db)
    }
    
    pub fn find_command(&self, text: &str) -> Option<&Command> {
        let text_lower = text.to_lowercase();
        
        // Ищем точное совпадение
        if let Some(&id) = self.verb_index.get(&text_lower) {
            return self.commands.iter().find(|c| c.id == id);
        }
        
        // Ищем по вхождению
        for cmd in &self.commands {
            if text_lower.contains(&cmd.verb) {
                return Some(cmd);
            }
            for syn in &cmd.synonyms {
                if text_lower.contains(syn) {
                    return Some(cmd);
                }
            }
        }
        
        None
    }
    
    pub fn get_by_category(&self, category: &str) -> Vec<&Command> {
        self.commands.iter()
            .filter(|c| c.category == category)
            .collect()
    }
    
    pub fn get_all(&self) -> &Vec<Command> {
        &self.commands
    }
    
    pub fn get_stats(&self) -> (usize, usize) {
        (self.commands.len(), self.verb_index.len())
    }
}
