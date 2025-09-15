#![allow(dead_code)]  

// src/lib.rs - Tests for the indexer
mod db;
mod config;
mod constants;

#[cfg(test)]
mod tests {
    use super::db::Db;  
    use num_bigint::BigInt;
    use std::str::FromStr;  

    #[test]
    fn test_db_init_and_query() {
        let db = Db::new_memory().unwrap();  
        let net_flow = db.get_cumulative_net_flow().unwrap();
        assert_eq!(net_flow, "0");
    }

    #[test]
    fn test_update_net_flow() {
        let db = Db::new_memory().unwrap();  
        
        // Debug prints (remove after confirming)
        let initial_net_flow = db.get_cumulative_net_flow().unwrap();
        println!("Initial net flow: {}", initial_net_flow);
        
        let delta = BigInt::from(1000000000000000000i64);  // 1 POL in wei
        println!("Delta value: {}", delta);
        
        db.update_net_flow(delta.clone()).unwrap();
        
        let net_flow = db.get_cumulative_net_flow().unwrap();
        println!("Final net flow after update: {}", net_flow);
        
        let updated = BigInt::from_str(&net_flow).unwrap();
        assert_eq!(updated, delta);
    }

    #[test]
    fn test_constants_binance_addresses() {
        let addresses = super::constants::get_binance_addresses();
        assert_eq!(addresses.len(), 6);
        assert!(addresses.contains(&"0xf977814e90da44bfa03b6295a0616a897441acec".to_string()));
    }

    // Bonus: Test outflow (negative delta) and reset
    #[test]
    fn test_update_net_flow_outflow() {
        let db = Db::new_memory().unwrap();
        let delta = BigInt::from(1000000000000000000i64);  // 1 POL
        let negative_delta = -delta.clone();

        // Start with inflow
        db.update_net_flow(delta.clone()).unwrap();
        assert_eq!(db.get_cumulative_net_flow().unwrap(), delta.to_string());

        // Outflow: subtract
        db.update_net_flow(negative_delta.clone()).unwrap();
        assert_eq!(db.get_cumulative_net_flow().unwrap(), "0");

        // Reset and verify
        db.reset_net_flow().unwrap();
        assert_eq!(db.get_cumulative_net_flow().unwrap(), "0");
    }
}