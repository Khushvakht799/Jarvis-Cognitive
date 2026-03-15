import sqlite3
import time

# Подключаемся к базе
conn = sqlite3.connect('jarvis_knowledge.db')
cursor = conn.cursor()

# Тестовые документы
documents = [
    ("Графовая память для ИИ", 
     "Графовая память представляет собой структуру данных, где информация хранится в виде узлов и связей между ними. Это основа для построения когнитивных систем.",
     "research_paper"),
     
    ("Бинарные графы и эмбеддинги", 
     "Бинарные графы позволяют эффективно хранить и обрабатывать семантические связи. Эмбеддинги преобразуют текст в векторные представления.",
     "technical_blog"),
     
    ("Онтологические уровни Jarvis", 
     "Jarvis использует 10 онтологических уровней: от логики до оркестрации. Каждый уровень отвечает за свой аспект обработки информации.",
     "documentation"),
     
    ("Нейросети и глубокое обучение", 
     "Современные нейросети используют многослойные архитектуры для обработки данных. Графы вычислений лежат в основе всех фреймворков.",
     "tutorial"),
     
    ("Алгоритмы на графах", 
     "Поиск в глубину, поиск в ширину, алгоритм Дейкстры — все эти алгоритмы работают с графовыми структурами данных.",
     "lecture")
]

# Добавляем документы
for title, content, source in documents:
    cursor.execute(
        "INSERT INTO documents (title, content, source, created_at) VALUES (?, ?, ?, ?)",
        (title, content, source, int(time.time()))
    )
    doc_id = cursor.lastrowid
    
    # Добавляем теги
    tags = []
    if "граф" in title.lower():
        tags.append("графы")
    if "нейросет" in content.lower():
        tags.append("нейросети")
    if "алгоритм" in content.lower():
        tags.append("алгоритмы")
    
    for tag in tags:
        cursor.execute("INSERT OR IGNORE INTO tags (name) VALUES (?)", (tag,))
        cursor.execute("SELECT id FROM tags WHERE name = ?", (tag,))
        tag_id = cursor.fetchone()[0]
        cursor.execute("INSERT INTO document_tags (doc_id, tag_id) VALUES (?, ?)", (doc_id, tag_id))

conn.commit()
conn.close()
print("✅ База данных заполнена тестовыми документами")
