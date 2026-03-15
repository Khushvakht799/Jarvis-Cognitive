use jarvis_cognitive::knowledge_base::KnowledgeBase;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("📦 Создаю базу данных...");
    
    // Используем переменную, чтобы убрать предупреждение
    let db = KnowledgeBase::new("jarvis_knowledge.db")?;
    println!("✅ База данных создана (таблицы: documents, tags, document_tags)");
    
    Ok(())
}
