use rusqlite::{Connection, params};


#[derive(Debug, Clone)]
pub struct Chain {
    pub intent_vector: Vec<u8>,
    pub actions: Vec<u8>,
    pub level_mask: u64,
    pub hash_signature: u64,
    pub success_rate: f32,
    pub avg_time_ms: f32,
    pub p95_time_ms: f32,
    pub created_at: i64,
    pub last_used: i64,
}

pub struct ReplayBuffer {
    db: Connection,
}

impl ReplayBuffer {
    pub fn new(path: &str) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        
        db.execute(
            "CREATE TABLE IF NOT EXISTS chains (
                intent_vector BLOB NOT NULL,
                actions BLOB NOT NULL,
                level_mask INTEGER NOT NULL,
                hash_signature INTEGER NOT NULL,
                success_rate REAL NOT NULL,
                avg_time_ms REAL NOT NULL,
                p95_time_ms REAL NOT NULL,
                created_at INTEGER NOT NULL,
                last_used INTEGER NOT NULL
            )",
            [],
        )?;
        
        db.execute("CREATE INDEX IF NOT EXISTS idx_level_mask ON chains(level_mask)", [])?;
        db.execute("CREATE INDEX IF NOT EXISTS idx_hash ON chains(hash_signature)", [])?;
        
        Ok(Self { db })
    }
    
    pub fn store_chain(&self, chain: Chain) -> rusqlite::Result<()> {
        self.db.execute(
            "INSERT INTO chains VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                chain.intent_vector,
                chain.actions,
                chain.level_mask,
                chain.hash_signature,
                chain.success_rate,
                chain.avg_time_ms,
                chain.p95_time_ms,
                chain.created_at,
                chain.last_used
            ],
        )?;
        Ok(())
    }
    
    pub fn find_by_level(&self, level_mask: u64) -> Vec<Chain> {
        let mut stmt = self.db.prepare(
            "SELECT * FROM chains WHERE level_mask & ? > 0 ORDER BY success_rate DESC LIMIT 100"
        ).unwrap();
        
        let rows = stmt.query_map([level_mask], |row| {
            Ok(Chain {
                intent_vector: row.get(0)?,
                actions: row.get(1)?,
                level_mask: row.get(2)?,
                hash_signature: row.get(3)?,
                success_rate: row.get(4)?,
                avg_time_ms: row.get(5)?,
                p95_time_ms: row.get(6)?,
                created_at: row.get(7)?,
                last_used: row.get(8)?,
            })
        }).unwrap();
        
        rows.filter_map(Result::ok).collect()
    }
}
