// models.rs - This file defines the data structures (models) for our blockchain
// These are like blueprints that describe what data we want to store

use serde::{Deserialize, Serialize}; // Import serialization traits
use std::collections::HashMap; // Import HashMap for storing key-value pairs
use alloy::primitives::{Address, B256, U256};

/// Account represents an Ethereum account (address + balance + nonce)
/// This is similar to a bank account but for blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    // The unique address of the account (like a bank account number)
    // In Ethereum, this is a 20-byte address (40 hex characters)
    pub address: Address,

    // The balance of Ether (ETH) in the account
    // We use a string to avoid precision issues with floating point numbers
    pub balance: U256,

    // Nonce: A counter that prevents replay attacks
    // Each transaction must have a nonce one higher than the previous transaction
    pub nonce: u64,

    // Optional: Storage for smart contract data
    // This is a HashMap where keys are storage slots and values are the stored data
    pub storage: Option<HashMap<String, String>>,

    // Optional: Bytecode for smart contracts (empty for regular accounts)
    pub code: Option<String>,
}

/// Transaction represents a blockchain transaction
/// This is like a check or wire transfer in traditional banking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    // Unique identifier for this transaction
    pub hash: String,

    // Address of the account sending the transaction (from)
    pub from: String,

    // Address of the account receiving the transaction (to)
    // Can be empty for contract creation transactions
    pub to: Option<String>,

    // Amount of Ether being transferred
    pub value: String,

    // Gas price: How much the sender is willing to pay per unit of gas
    pub gas_price: u64,

    // Gas limit: Maximum amount of gas this transaction can use
    pub gas_limit: u64,

    // Nonce: Must match the sender's current nonce
    pub nonce: u64,

    // Optional: Data payload (for smart contract calls)
    pub data: Option<String>,

    // Digital signature proving the sender authorized this transaction
    pub signature: String,
}

/// Block represents a collection of transactions in the blockchain
/// Think of it like a page in a ledger book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    // Block number (height) in the blockchain
    pub number: u64,

    // Hash of this block (unique identifier)
    pub hash: String,

    // Hash of the previous block (creates the chain)
    pub parent_hash: String,

    // Timestamp when the block was created
    pub timestamp: u64,

    // Address of the validator/miner who created this block
    pub miner: String,

    // List of transactions included in this block
    pub transactions: Vec<Transaction>,

    // Gas used by all transactions in this block
    pub gas_used: u64,

    // Gas limit for this block
    pub gas_limit: u64,
}

/// DatabaseResult is a type alias for Result<T, anyhow::Error>
/// This makes error handling easier - instead of writing Result<T, anyhow::Error>
/// everywhere, we can just write DatabaseResult<T>
pub type DatabaseResult<T> = Result<T, anyhow::Error>;
