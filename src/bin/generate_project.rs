use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Использование: generate_project <файл_проекта.json>");
        process::exit(1);
    }
    
    let json_file = &args[1];
    println!("📦 Читаю файл: {}", json_file);
    
    match fs::read_to_string(json_file) {
        Ok(content) => {
            println!("✅ Файл прочитан, {} байт", content.len());
            println!("📋 Первые 100 символов:\n{}", &content[..100.min(content.len())]);
        }
        Err(e) => {
            eprintln!("❌ Ошибка чтения файла: {}", e);
            process::exit(1);
        }
    }
}
