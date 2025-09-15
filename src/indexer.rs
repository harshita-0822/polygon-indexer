use ethers::providers::{Provider, Ws, StreamExt};
use ethers::middleware::Middleware;  
use ethers::types::{Block, Transaction, Address, U256};  
use std::collections::HashSet;  
use crate::db::Db;
use crate::constants::get_binance_addresses;
use num_bigint::BigInt;
use num_traits::Zero;
use eyre::Result as EyreResult;
use std::str::FromStr;
use std::sync::Arc;

// ERC-20 transfer function signature
const TRANSFER_SIG: [u8; 4] = [0xa9, 0x05, 0x9c, 0xbb];

pub async fn start_indexer(db: Arc<Db>, rpc_url: String, pol_contract_str: String) -> EyreResult<()> {
    let pol_contract: Address = pol_contract_str.parse().map_err(|e| eyre::eyre!("Invalid POL contract: {}", e))?;
    let provider = Provider::<Ws>::connect(rpc_url).await
        .map_err(|e| eyre::eyre!("Failed to connect to WS: {}", e))?;
    let provider = Arc::new(provider);

    println!("Subscribed to new blocks on Polygon (POL contract: {:?})...", pol_contract);

    let mut stream = provider.subscribe_blocks().await
        .map_err(|e| eyre::eyre!("Failed to subscribe to blocks: {}", e))?;

    while let Some(block_header) = stream.next().await {
        let block_number = block_header.number
            .ok_or_else(|| eyre::eyre!("No block number"))?
            .as_u64();

        println!("New block: {}", block_number);

        if db.is_block_processed(block_number)? {
            println!("Block {} already processed, skipping.", block_number);
            continue;
        }

        // Fetch full block with transactions
        let full_block = provider.get_block_with_txs(block_number)
            .await?
            .ok_or_else(|| eyre::eyre!("Block {} not found", block_number))?;

        process_block(db.as_ref(), &full_block, block_number, &pol_contract).await?;

        // Mark as processed
        db.insert_block(block_number, full_block.hash.unwrap_or_default(), full_block.timestamp.as_u64())?;

        println!("Processed block {} ({} txs)", block_number, full_block.transactions.len());
    }

    Ok(())
}

async fn process_block(
    db: &Db,
    block: &Block<Transaction>,
    block_number: u64,
    pol_contract: &Address,
) -> EyreResult<()> {
    let timestamp = block.timestamp.as_u64();
    let binance_addresses: HashSet<String> = get_binance_addresses();  // Your return type

    for tx in &block.transactions {
        process_transaction(db, tx, pol_contract, &binance_addresses, timestamp, block_number).await?;
    }

    Ok(())
}

async fn process_transaction(
    db: &Db,
    tx: &Transaction,
    pol_contract: &Address,
    binance_addresses: &HashSet<String>,  // Match your constants (HashSet)
    timestamp: u64,
    block_number: u64,
) -> EyreResult<()> {
    // Filter: Must be a call to POL contract
    let _tx_to = match tx.to {  
    Some(to) if to == *pol_contract => to,
    _ => return Ok(()),  // Not POL interaction
};

    // Check for transfer function sig (ERC-20 transfer)
    if !tx.input.0.starts_with(&TRANSFER_SIG) {
        return Ok(());  // Not a transfer
    }

    // Decode: Skip offset (first 32 bytes), to_addr (next 32), value (next 32)
    if tx.input.0.len() < 68 {
        return Ok(());  
    }
    let to_slice = &tx.input.0[16..36];  // Padded to_addr
    let value_slice = &tx.input.0[36..68];  
    let to_addr = Address::from_slice(to_slice);
    let value = U256::from_big_endian(value_slice);

    if value.is_zero() {
        return Ok(());  // Zero transfer
    }

    let from_lower = format!("{:?}", tx.from).to_lowercase();
    let to_lower = format!("{:?}", to_addr).to_lowercase();

    let is_to_binance = binance_addresses.contains(&to_lower);
    let is_from_binance = binance_addresses.contains(&from_lower);

    if !is_to_binance && !is_from_binance {
        return Ok(());  // Irrelevant
    }

    // Insert raw transfer
    let direction = if is_to_binance { "in" } else { "out" };
    db.insert_transfer(
        tx.hash,
        block_number,
        tx.from,
        to_addr,
        value,
        timestamp,
        direction,
    )?;

    // Compute and update delta (per tx)
    let value_big = BigInt::from_str(&value.to_string()).map_err(|e| eyre::eyre!("Parse error: {}", e))?;
    let delta = if is_to_binance {
        value_big
    } else {
        -value_big
    };

    db.update_net_flow(delta.clone())?;
    let current_net = db.get_cumulative_net_flow()?;
    println!("POL Transfer: {} wei {} Binance (delta: {}, new total: {})", value, direction, delta, current_net);

    Ok(())
}