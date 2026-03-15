use std::env;
use jarvis_cognitive::command_db::CommandDatabase;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Загружаем базу команд
    let cmd_db = match CommandDatabase::load_from_file("data/commands.json") {
        Ok(db) => db,
        Err(e) => {
            eprintln!("❌ Ошибка загрузки команд: {}", e);
            return;
        }
    };
    
    if args.len() > 1 {
        let command = args[1..].join(" ");
        println!("🧠 Обработка команды: {}", command);
        
        if let Some(cmd) = cmd_db.find_command(&command) {
            println!("📋 Найдена команда: {} (категория: {})", cmd.verb, cmd.category);
            println!("   {}", cmd.description);
            
            match cmd.id {
                1 => handle_search(&command),
                2 => handle_generate(&command),
                3 => handle_analyze(&command),
                4 => handle_stats(),
                5 => show_help(&cmd_db),
                _ => println!("❓ Команда не реализована"),
            }
        } else {
            println!("❓ Команда не найдена в базе. Введите 'помощь' для списка команд.");
        }
    } else {
        show_help(&cmd_db);
    }
}

fn handle_search(command: &str) {
    use jarvis_cognitive::knowledge_base::KnowledgeBase;
    
    println!("🔍 ВЫПОЛНЯЮ ПОИСК...");
    
    let query = command
        .replace("найди", "")
        .replace("ищи", "")
        .replace("поиск", "")
        .trim()
        .to_string();
    
    if query.is_empty() {
        println!("❌ Укажите поисковый запрос");
        return;
    }
    
    match KnowledgeBase::new("jarvis_knowledge.db") {
        Ok(db) => {
            match db.search(&query) {
                Ok(results) => {
                    if results.is_empty() {
                        println!("📋 Ничего не найдено по запросу '{}'", query);
                    } else {
                        println!("📋 Найдено {} результатов:", results.len());
                        for (i, (title, content, relevance)) in results.iter().enumerate() {
                            println!("\n   {}. {}", i+1, title);
                            println!("      Релевантность: {:.2}", relevance);
                            println!("      {}", &content[..100.min(content.len())]);
                        }
                    }
                }
                Err(e) => {
                    println!("❌ Ошибка поиска: {}", e);
                }
            }
        }
        Err(e) => {
            println!("❌ Ошибка подключения к базе: {}", e);
        }
    }
}

fn handle_generate(command: &str) {
    println!("🛠️ ГЕНЕРАЦИЯ КОДА...");
    
    let module = command
        .replace("создай", "")
        .replace("сгенерируй", "")
        .replace("сделай", "")
        .trim()
        .to_string();
    
    if module.is_empty() {
        println!("❌ Укажите, что создать");
        return;
    }
    
    if module.contains("граф") {
        println!("📦 Генерирую модуль для работы с графами...");
    } else {
        println!("📦 Шаблон для модуля '{}'", module);
    }
}

fn handle_analyze(command: &str) {
    println!("📊 АНАЛИЗ АРХИТЕКТУРЫ...");
    
    let target = command
        .replace("анализируй", "")
        .replace("проанализируй", "")
        .replace("исследуй", "")
        .trim()
        .to_string();
    
    println!("🔬 Анализирую '{}'...", if target.is_empty() { "текущий проект" } else { &target });
}

fn handle_stats() {
    use jarvis_cognitive::knowledge_base::KnowledgeBase;
    
    println!("📊 СТАТИСТИКА СИСТЕМЫ...");
    
    let cmd_db = CommandDatabase::load_from_file("data/commands.json").unwrap();
    let (cmd_count, verb_count) = cmd_db.get_stats();
    println!("   Команд в базе: {} ({} глаголов с синонимами)", cmd_count, verb_count);
    
    match KnowledgeBase::new("jarvis_knowledge.db") {
        Ok(db) => {
            match db.get_stats() {
                Ok((docs, tags, relations)) => {
                    println!("   Документов в БД: {}", docs);
                    println!("   Тегов: {}", tags);
                    println!("   Связей: {}", relations);
                }
                Err(e) => {
                    println!("❌ Ошибка получения статистики БД: {}", e);
                }
            }
        }
        Err(e) => {
            println!("❌ Ошибка подключения к БД: {}", e);
        }
    }
}

fn show_help(cmd_db: &CommandDatabase) {
    println!("╔════════════════════════════════════════════════════╗");
    println!("║     JARVIS COGNITIVE ENGINE v2.0                  ║");
    println!("║           {} команд доступно                       ║", cmd_db.get_all().len());
    println!("╠════════════════════════════════════════════════════╣");
    
    let mut last_category = String::new();
    for cmd in cmd_db.get_all() {
        if cmd.category != last_category {
            println!("║");
            println!("║  [{}]", cmd.category.to_uppercase());
            last_category = cmd.category.clone();
        }
        println!("║   • {} — {}", cmd.verb, cmd.description);
    }
    
    println!("╠════════════════════════════════════════════════════╣");
    println!("║ Пример: jarvis \"найди графы\"                      ║");
    println!("║         jarvis \"создай модуль для графов\"         ║");
    println!("║         jarvis помощь                               ║");
    println!("╚════════════════════════════════════════════════════╝");
}
