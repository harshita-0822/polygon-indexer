use rusqlite::{params, Connection, Result as SqlResult, Row};
use ethers::types::{U256, H256, Address};
use chrono::Utc;
use num_bigint::BigInt;
use num_traits::Zero;
use std::str::FromStr;
use std::sync::Arc;
pub struct Db {
    conn: Connection,
}

impl Db {
    // For production: File-based persistent DB
    pub fn new(path: &str) -> SqlResult<Self> {
        let conn = Connection::open(path)?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        Self::init_schema(&conn)?;
        Ok(Self { conn })
    }

    // For tests: In-memory (ephemeral, resets automatically)
    pub fn new_memory() -> SqlResult<Self> {
        let conn = Connection::open(":memory:")?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        Self::init_schema(&conn)?;
        Ok(Self { conn })
    }

    fn init_schema(conn: &Connection) -> SqlResult<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS blocks (
                block_number INTEGER PRIMARY KEY,
                hash TEXT NOT NULL,
                timestamp INTEGER NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS relevant_transfers (
                tx_hash TEXT PRIMARY KEY,
                block_number INTEGER NOT NULL,
                from_addr TEXT NOT NULL,
                to_addr TEXT NOT NULL,
                value TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                direction TEXT NOT NULL  -- 'in' or 'out'
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS net_flows (
                id INTEGER PRIMARY KEY DEFAULT 1,
                cumulative_net TEXT NOT NULL DEFAULT '0',
                last_updated INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )?;

        // Insert initial row if not exists
        conn.execute(
            "INSERT OR IGNORE INTO net_flows (id, cumulative_net, last_updated) VALUES (1, '0', 0)",
            [],
        )?;
        Ok(())
    }

    pub fn insert_block(&self, number: u64, hash: H256, timestamp: u64) -> SqlResult<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO blocks (block_number, hash, timestamp) VALUES (?1, ?2, ?3)",
            params![number as i64, format!("{:?}", hash), timestamp as i64],
        )?;
        Ok(())
    }

    pub fn is_block_processed(&self, number: u64) -> SqlResult<bool> {
        let mut stmt = self.conn.prepare("SELECT 1 FROM blocks WHERE block_number = ?1")?;
        let exists = stmt.exists(params![number as i64])?;
        Ok(exists)
    }

    pub fn insert_transfer(
        &self,
        tx_hash: H256,
        block_number: u64,
        from: Address,
        to: Address,
        value: U256,
        timestamp: u64,
        direction: &str,
    ) -> SqlResult<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO relevant_transfers (tx_hash, block_number, from_addr, to_addr, value, timestamp, direction)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                format!("{:?}", tx_hash),
                block_number as i64,
                format!("{:?}", from).to_lowercase(),
                format!("{:?}", to).to_lowercase(),
                value.to_string(),  // U256 as decimal string
                timestamp as i64,
                direction,
            ],
        )?;
        Ok(())
    }

    // Reset cumulative net flow to 0 (for testing or manual cleanup)
    pub fn reset_net_flow(&self) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE net_flows SET cumulative_net = '0', last_updated = 0 WHERE id = 1",
            [],
        )?;
        Ok(())
    }

    pub fn update_net_flow(&self, delta: BigInt) -> SqlResult<()> {
        // Safely get current using query_row_and_then (3 args: query, params, closure)
        let current_str = self.conn.query_row_and_then(
            "SELECT cumulative_net FROM net_flows WHERE id = 1",
            [],
            |row: &Row<'_>| row.get::<_, String>(0),
        ).unwrap_or_else(|_| "0".to_string());  // Default "0" on error/no row

        let mut net = BigInt::from_str(&current_str).unwrap_or_else(|_| BigInt::zero());
        net += &delta;  // Use &delta for efficiency
        let now = Utc::now().timestamp();

        self.conn.execute(
            "UPDATE net_flows SET cumulative_net = ?1, last_updated = ?2 WHERE id = 1",
            params![net.to_string(), now],
        )?;
        Ok(())
    }

    pub fn get_cumulative_net_flow(&self) -> SqlResult<String> {
        // Safely get using query_row_and_then (3 args: query, params, closure)
        self.conn.query_row_and_then(
            "SELECT cumulative_net FROM net_flows WHERE id = 1",
            [],
            |row: &Row<'_>| row.get::<_, String>(0),
        ).or_else(|_| Ok("0".to_string()))  // Default "0" on error/no row
    }
}