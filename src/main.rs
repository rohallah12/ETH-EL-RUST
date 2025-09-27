// main.rs - This is the entry point of our blockchain application
// It connects to the database and creates the genesis block from config

// Import our custom modules
mod database; // Import the database functions
mod models; // Import the data structures (Account, Transaction, Block)

// Import the specific types we need
use database::BlockchainDatabase;
use models::Block;
use std::fs; // For reading files

fn main() {
    println!("🚀 Starting RSChain - Rust Blockchain Implementation");
    println!("=====================================================");

    // Step 1: Create a new database connection
    // This will create a file called "blockchain.db" in the current directory
    println!("\n📁 Setting up database...");
    let db = match BlockchainDatabase::new("blockchain.db") {
        Ok(database) => {
            println!("✅ Database connected successfully!");
            database
        }
        Err(error) => {
            println!("❌ Failed to connect to database: {}", error);
            return; // Exit the program if database connection fails
        }
    };

    // Step 2: Read the genesis block from config file
    println!("\n📄 Reading genesis block from config...");

    // Read the config.json file
    let config_content = match fs::read_to_string("config.json") {
        Ok(content) => content,
        Err(error) => {
            println!("❌ Failed to read config.json: {}", error);
            return;
        }
    };

    // Parse the JSON config to get genesis block
    let genesis_block: Block = {
        // First parse the config as JSON value
        let config: serde_json::Value = match serde_json::from_str(&config_content) {
            Ok(config) => config,
            Err(error) => {
                println!("❌ Failed to parse config.json: {}", error);
                return;
            }
        };

        // Extract the genesis_block from the config
        let genesis_data = &config["genesis_block"];

        // Convert JSON to Block struct
        match serde_json::from_value(genesis_data.clone()) {
            Ok(block) => block,
            Err(error) => {
                println!("❌ Failed to parse genesis block from config: {}", error);
                return;
            }
        }
    };

    println!("✅ Genesis block loaded from config:");
    println!("   Block Number: {}", genesis_block.number);
    println!("   Block Hash: {}", genesis_block.hash);
    println!("   Timestamp: {}", genesis_block.timestamp);

    // Step 3: Store the genesis block in the database
    println!("\n💾 Storing genesis block...");
    if let Err(error) = db.store_block(&genesis_block) {
        println!("❌ Failed to store genesis block: {}", error);
        return;
    }

    // Step 4: Verify the genesis block was stored
    println!("\n🔍 Verifying genesis block storage...");
    match db.get_latest_block_number() {
        Ok(Some(number)) => {
            println!("✅ Genesis block stored successfully!");
            println!("   Latest block number: {}", number);
        }
        Ok(None) => println!("❌ No blocks found in database"),
        Err(error) => println!("❌ Error getting latest block: {}", error),
    }

    println!("\n🎉 Genesis block setup completed!");
    println!("📁 Database file 'blockchain.db' has been created with the genesis block.");
}
