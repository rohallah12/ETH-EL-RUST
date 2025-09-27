// database.rs - This file handles all database operations for our blockchain
// It sets up SQLite tables and provides functions to store/retrieve blockchain data

use crate::models::{Account, Block, DatabaseResult, Transaction};
use rusqlite::{params, Connection};

/// BlockchainDatabase is our main database struct
/// It wraps a SQLite connection and provides blockchain-specific operations
pub struct BlockchainDatabase {
    // SQLite connection - this is our link to the database file
    connection: Connection,
}

impl BlockchainDatabase {
    /// Create a new database connection
    /// This function opens or creates a SQLite database file
    pub fn new(database_path: &str) -> DatabaseResult<Self> {
        // Open the SQLite database file
        // If the file doesn't exist, SQLite will create it automatically
        let connection = Connection::open(database_path)?;

        // Create our new database instance
        let db = BlockchainDatabase { connection };

        // Initialize the database by creating all necessary tables
        db.initialize_tables()?;

        Ok(db)
    }

    /// Initialize all database tables
    /// This function creates the table structure for storing blockchain data
    fn initialize_tables(&self) -> DatabaseResult<()> {
        // Create accounts table
        // This stores information about blockchain accounts (addresses)
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS accounts (
                address TEXT PRIMARY KEY,           -- Unique address (20 bytes as hex string)
                balance TEXT NOT NULL,              -- Account balance in Wei (smallest ETH unit)
                nonce INTEGER NOT NULL,             -- Transaction counter for replay protection
                storage TEXT,                       -- JSON string of storage data (for contracts)
                code TEXT                           -- Contract bytecode (for contracts)
            )",
            [], // No parameters needed for this query
        )?;

        // Create transactions table
        // This stores all blockchain transactions
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS transactions (
                hash TEXT PRIMARY KEY,              -- Unique transaction hash
                block_number INTEGER,               -- Block this transaction is in
                from_address TEXT NOT NULL,         -- Sender address
                to_address TEXT,                    -- Recipient address (NULL for contract creation)
                value TEXT NOT NULL,                -- Amount being transferred
                gas_price INTEGER NOT NULL,         -- Price per unit of gas
                gas_limit INTEGER NOT NULL,         -- Maximum gas allowed
                nonce INTEGER NOT NULL,             -- Sender's nonce
                data TEXT,                          -- Transaction data (for contract calls)
                signature TEXT NOT NULL,            -- Digital signature
                timestamp INTEGER                   -- When transaction was created
            )",
            [],
        )?;

        // Create blocks table
        // This stores blockchain blocks
        self.connection.execute(
            "CREATE TABLE IF NOT EXISTS blocks (
                number INTEGER PRIMARY KEY,         -- Block number (height)
                hash TEXT UNIQUE NOT NULL,          -- Block hash
                parent_hash TEXT NOT NULL,          -- Previous block hash
                timestamp INTEGER NOT NULL,         -- Block creation time
                miner TEXT NOT NULL,                -- Address of block creator
                gas_used INTEGER NOT NULL,          -- Total gas used in block
                gas_limit INTEGER NOT NULL          -- Block gas limit
            )",
            [],
        )?;

        // Create indexes for faster queries
        // Indexes make database lookups much faster

        // Index on block_number in transactions (for finding transactions in a block)
        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_transactions_block_number ON transactions(block_number)",
            [],
        )?;

        // Index on from_address in transactions (for finding transactions from an address)
        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_transactions_from ON transactions(from_address)",
            [],
        )?;

        // Index on to_address in transactions (for finding transactions to an address)
        self.connection.execute(
            "CREATE INDEX IF NOT EXISTS idx_transactions_to ON transactions(to_address)",
            [],
        )?;

        println!("✅ Database tables initialized successfully!");
        Ok(())
    }

    /// Store an account in the database
    /// This saves account information (balance, nonce, etc.)
    pub fn store_account(&self, account: &Account) -> DatabaseResult<()> {
        // Convert storage HashMap to JSON string if it exists
        let storage_json = match &account.storage {
            Some(storage) => Some(serde_json::to_string(storage)?),
            None => None,
        };

        // Insert or update the account in the database
        self.connection.execute(
            "INSERT OR REPLACE INTO accounts (address, balance, nonce, storage, code) 
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                account.address,
                account.balance,
                account.nonce,
                storage_json,
                account.code
            ],
        )?;

        println!("💾 Stored account: {}", account.address);
        Ok(())
    }

    /// Retrieve an account from the database
    /// This gets account information by address
    pub fn get_account(&self, address: &str) -> DatabaseResult<Option<Account>> {
        // Query the database for an account with the given address
        let mut stmt = self.connection.prepare(
            "SELECT address, balance, nonce, storage, code FROM accounts WHERE address = ?1",
        )?;

        // Execute the query and try to get the first (and only) result
        let account_result = stmt.query_row(params![address], |row| {
            // Parse the storage JSON back to HashMap if it exists
            let storage: Option<String> = row.get(3)?;
            let storage_map = if let Some(storage_str) = storage {
                if storage_str.is_empty() {
                    None
                } else {
                    Some(serde_json::from_str(&storage_str).map_err(|e| {
                        rusqlite::Error::InvalidParameterName(format!("JSON parsing error: {}", e))
                    })?)
                }
            } else {
                None
            };

            // Create and return the Account struct
            Ok(Account {
                address: row.get(0)?,
                balance: row.get(1)?,
                nonce: row.get(2)?,
                storage: storage_map,
                code: row.get(4)?,
            })
        });

        match account_result {
            Ok(account) => {
                println!("📖 Retrieved account: {}", address);
                Ok(Some(account))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                println!("❌ Account not found: {}", address);
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Store a transaction in the database
    pub fn store_transaction(
        &self,
        transaction: &Transaction,
        block_number: u64,
        timestamp: u64,
    ) -> DatabaseResult<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO transactions 
             (hash, block_number, from_address, to_address, value, gas_price, gas_limit, nonce, data, signature, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                transaction.hash,
                block_number,
                transaction.from,
                transaction.to,
                transaction.value,
                transaction.gas_price,
                transaction.gas_limit,
                transaction.nonce,
                transaction.data,
                transaction.signature,
                timestamp
            ],
        )?;

        println!("💾 Stored transaction: {}", transaction.hash);
        Ok(())
    }

    /// Retrieve a transaction by its hash
    pub fn get_transaction(&self, hash: &str) -> DatabaseResult<Option<Transaction>> {
        let mut stmt = self.connection.prepare(
            "SELECT hash, from_address, to_address, value, gas_price, gas_limit, nonce, data, signature 
             FROM transactions WHERE hash = ?1"
        )?;

        let transaction_result = stmt.query_row(params![hash], |row| {
            Ok(Transaction {
                hash: row.get(0)?,
                from: row.get(1)?,
                to: row.get(2)?,
                value: row.get(3)?,
                gas_price: row.get(4)?,
                gas_limit: row.get(5)?,
                nonce: row.get(6)?,
                data: row.get(7)?,
                signature: row.get(8)?,
            })
        });

        match transaction_result {
            Ok(transaction) => {
                println!("📖 Retrieved transaction: {}", hash);
                Ok(Some(transaction))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                println!("❌ Transaction not found: {}", hash);
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Store a block in the database
    pub fn store_block(&self, block: &Block) -> DatabaseResult<()> {
        // First store the block itself
        self.connection.execute(
            "INSERT OR REPLACE INTO blocks (number, hash, parent_hash, timestamp, miner, gas_used, gas_limit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                block.number,
                block.hash,
                block.parent_hash,
                block.timestamp,
                block.miner,
                block.gas_used,
                block.gas_limit
            ],
        )?;

        // Then store all transactions in the block
        for transaction in &block.transactions {
            self.store_transaction(transaction, block.number, block.timestamp)?;
        }

        println!(
            "💾 Stored block #{} with {} transactions",
            block.number,
            block.transactions.len()
        );
        Ok(())
    }

    /// Get the latest block number
    /// This is useful for getting the current blockchain height
    pub fn get_latest_block_number(&self) -> DatabaseResult<Option<u64>> {
        let mut stmt = self.connection.prepare("SELECT MAX(number) FROM blocks")?;

        let result = stmt.query_row([], |row| {
            Ok(row.get::<_, Option<i64>>(0)?.unwrap_or(0) as u64)
        });

        match result {
            Ok(number) => Ok(Some(number)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get all accounts (useful for debugging)
    pub fn get_all_accounts(&self) -> DatabaseResult<Vec<Account>> {
        let mut stmt = self
            .connection
            .prepare("SELECT address, balance, nonce, storage, code FROM accounts")?;
        let account_iter = stmt.query_map([], |row| {
            let storage: Option<String> = row.get(3)?;
            let storage_map = if let Some(storage_str) = storage {
                if storage_str.is_empty() {
                    None
                } else {
                    Some(serde_json::from_str(&storage_str).unwrap_or_default())
                }
            } else {
                None
            };

            Ok(Account {
                address: row.get(0)?,
                balance: row.get(1)?,
                nonce: row.get(2)?,
                storage: storage_map,
                code: row.get(4)?,
            })
        })?;

        let mut accounts = Vec::new();
        for account in account_iter {
            accounts.push(account?);
        }

        Ok(accounts)
    }
}
