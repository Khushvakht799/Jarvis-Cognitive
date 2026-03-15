use rusqlite::{Connection, Result};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct KnowledgeBase {
    conn: Connection,
}

impl KnowledgeBase {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                content TEXT NOT NULL,
                source TEXT,
                created_at INTEGER NOT NULL
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS tags (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT UNIQUE NOT NULL
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS document_tags (
                doc_id INTEGER,
                tag_id INTEGER,
                FOREIGN KEY(doc_id) REFERENCES documents(id),
                FOREIGN KEY(tag_id) REFERENCES tags(id)
            )",
            [],
        )?;
        
        Ok(KnowledgeBase { conn })
    }
    
    pub fn add_document(&self, title: &str, content: &str, source: &str) -> Result<i64> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
            
        self.conn.execute(
            "INSERT INTO documents (title, content, source, created_at) VALUES (?1, ?2, ?3, ?4)",
            [title, content, source, &timestamp.to_string()],
        )?;
        
        Ok(self.conn.last_insert_rowid())
    }
    
    pub fn add_tag(&self, doc_id: i64, tag: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
            [tag],
        )?;
        
        let tag_id: i64 = self.conn.query_row(
            "SELECT id FROM tags WHERE name = ?1",
            [tag],
            |row| row.get(0),
        )?;
        
        self.conn.execute(
            "INSERT INTO document_tags (doc_id, tag_id) VALUES (?1, ?2)",
            [&doc_id.to_string(), &tag_id.to_string()],
        )?;
        
        Ok(())
    }
    
    pub fn search(&self, query: &str) -> Result<Vec<(String, String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT title, content, 
                    (LENGTH(content) - LENGTH(REPLACE(LOWER(content), LOWER(?1), ''))) / LENGTH(?1) as relevance
             FROM documents 
             WHERE content LIKE ?2 OR title LIKE ?2
             ORDER BY relevance DESC
             LIMIT 10"
        )?;
        
        let search_pattern = format!("%{}%", query);
        let rows = stmt.query_map([&query, &search_pattern as &dyn rusqlite::ToSql], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, f64>(2)?,
            ))
        })?;
        
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        
        Ok(results)
    }
    
    pub fn search_by_tag(&self, tag: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT d.title FROM documents d
             JOIN document_tags dt ON d.id = dt.doc_id
             JOIN tags t ON dt.tag_id = t.id
             WHERE t.name = ?1"
        )?;
        
        let rows = stmt.query_map([tag], |row| row.get(0))?;
        
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        
        Ok(results)
    }
    
    pub fn get_stats(&self) -> Result<(i64, i64, i64)> {
        let doc_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM documents",
            [],
            |row| row.get(0),
        )?;
        
        let tag_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM tags",
            [],
            |row| row.get(0),
        )?;
        
        let relation_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM document_tags",
            [],
            |row| row.get(0),
        )?;
        
        Ok((doc_count, tag_count, relation_count))
    }
}
