use eyre::Result;

#[derive(Debug, Clone)]
pub struct Config {
    pub rpc_url: String,  
    pub db_path: String,  
    pub pol_contract: String,  // "0x0000000000000000000000000000000000001010"
}

impl Config {
    pub fn load() -> Result<Self> {
    Ok(Self {
        rpc_url: std::env::var("POLYGON_RPC_URL").unwrap_or("wss://polygon-bor-rpc.publicnode.com".to_string()),
        db_path: "indexer.db".to_string(),
        pol_contract: "0x0000000000000000000000000000000000001010".to_string(),  // Native POL on Polygon
    })
}
}