# Polygon Indexer

A Real-Time Rust Application for Tracking POL Token Net-Flow on the Polygon Blockchain

## Overview

This project is a real-time Rust-based application designed to monitor and analyze the net-flow of POL tokens (Polygon’s native ERC-20 token) to and from Binance addresses on the Polygon blockchain. It includes a WebSocket-based indexer, a SQLite database for persistence, a CLI for querying net-flow, and a scalable architecture for future extensions.

## Features

- Real-time block subscription and processing via WebSocket.
- Filters and processes POL transfers involving Binance addresses.
- Stores raw transaction data and cumulative net-flow in a SQLite database.
- Provides a command-line interface (CLI) to query the current net-flow.
- Designed with scalability in mind for additional exchanges and tokens.

## Requirements

- Rust (latest stable version).
- SQLite (for database verification; install via [https://www.sqlite.org/download.html](https://www.sqlite.org/download.html)).
- A Polygon RPC endpoint (set via `POLYGON_RPC_URL` environment variable, e.g., `wss://polygon-bor-rpc.publicnode.com`).

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/harshita-0822/polygon-indexer.git
   cd polygon-indexer

2.Build the project:
bash cargo build


Usage

-Query Net-Flow:
bash
cargo run -- query

-Start Indexing:
bash $env:POLYGON_RPC_URL="wss://polygon-bor-rpc.publicnode.com"
cargo run -- index
Note: Use a reliable RPC (e.g., Alchemy free tier) for consistent results.

-Architecture

  Database Schema (SQLite):

    -blocks: Stores block metadata (block_number, hash, timestamp).
    -relevant_transfers: Raw POL transfer data (tx_hash, block_number, from_addr, to_addr, value, timestamp, direction).
    -net_flows: Tracks cumulative net-flow (id, cumulative_net, last_updated).


    Modules:

   - config.rs: Loads RPC URL and POL contract address.
   - constants.rs: Defines Binance addresses (extendable).
   - db.rs: Handles SQLite persistence.
   - indexer.rs: Manages real-time block processing.
   - main.rs: Implements the CLI entry point.



Scalability Strategy

-Extend constants.rs to use a HashMap<String, HashSet<String>> for multiple exchanges (e.g., Coinbase).
-Add an exchange column to the relevant_transfers table.
-Parameterize the pol_contract variable to support other ERC-20 tokens.
-Implement Tokio for parallel processing of multiple chains or exchanges.

Testing

-Run unit tests:
  bash cargo test
-Result: 4 tests pass (DB initialization, net-flow updates, outflows, constants).
-Runtime Verification: Processed 23 blocks during testing, with a net-flow of 0 (no Binance transfers detected in the sample run).

Troubleshooting

-No Transfers Detected: Run the indexer for a longer period or during high activity (check PolygonScan for POL/Binance transactions).
-Database Verification: Use the SQLite CLI (sqlite3 indexer.db) or DB Browser for SQLite to inspect tables.
-RPC Issues: Ensure a valid POLYGON_RPC_URL is set; consider a free Alchemy API key for reliability.

Repository
https://github.com/harshita-0822/polygon-indexer

Contact
Harshita Jain
jainh172020@gmail.com
Date Created: September 15, 2025