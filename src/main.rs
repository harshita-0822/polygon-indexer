mod config;
mod constants;
mod db;
mod indexer;

use clap::{Parser, Subcommand};
use std::sync::Arc;
use config::Config;
use db::Db;
use eyre::{Result, WrapErr};
use num_bigint::BigInt;
use num_traits::Zero;
use std::str::FromStr;  
use once_cell::sync::Lazy;  

// For wei-to-POL conversion (POL has 18 decimals)

static POL_DECIMALS: u32 = 18;
static POL_DENOMINATOR: Lazy<BigInt> = Lazy::new(|| BigInt::from(10u64).pow(POL_DECIMALS));
#[derive(Parser)]
#[command(name = "polygon-indexer", about = "Real-time POL net-flow indexer for Polygon")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start real-time indexing from current block
    Index {
        /// Optional RPC URL override (defaults to config)
        #[arg(long)]
        rpc_url: Option<String>,
    },
    /// Query current cumulative net-flow to Binance
    Query,
}


#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load().wrap_err("Failed to load config")?;

    let db = Arc::new(Db::new(&config.db_path).wrap_err("Failed to init DB")?);

    match cli.command {
        Some(Commands::Index { .. }) => {
            println!("Starting real-time indexing on Polygon RPC: {}", config.rpc_url);
            indexer::start_indexer(Arc::clone(&db), config.rpc_url.clone(), config.pol_contract.clone()).await
                .wrap_err("Indexer failed")?;
        }
        Some(Commands::Query) => {
            let net_flow_wei = db.get_cumulative_net_flow().wrap_err("Failed to query net-flow")?;
            let net_flow_pol = wei_to_pol(&net_flow_wei);
            println!("Cumulative Net-Flow to Binance: {} POL", net_flow_pol);
        }
        None => {
            eprintln!("No command specified. Defaulting to query. Use --help for options.");
            let net_flow_wei = db.get_cumulative_net_flow().wrap_err("Failed to query net-flow")?;
            let net_flow_pol = wei_to_pol(&net_flow_wei);
            println!("Initial Cumulative Net-Flow: {} POL", net_flow_pol);
        }
    }

    Ok(())
}


// Helper: Convert wei string to readable POL (e.g., "1000000000000000000" -> "1.0")
fn wei_to_pol(wei_str: &str) -> String {
    let wei = BigInt::from_str(wei_str).unwrap_or_else(|_| BigInt::zero());  
    let pol = if wei.is_zero() {  
        BigInt::zero()
    } else {
        wei / &*POL_DENOMINATOR  
    };
    format!("{pol}.0")
}