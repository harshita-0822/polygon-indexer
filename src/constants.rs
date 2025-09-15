use std::collections::HashSet;

pub fn get_binance_addresses() -> HashSet<String> {
    let addresses = vec![
        "0xf977814e90da44bfa03b6295a0616a897441acec",
        "0xe7804c37c13166ff0b37f5ae0bb07a3aebb6e245",
        "0x505e71695e9bc45943c58adec1650577bca68fd9",
        "0x290275e3db66394c52272398959845170e4dcb88",
        "0xd5c08681719445a5fdce2bda98b341a49050d821",
        "0x082489a616ab4d46d1947ee3f912e080815b08da",
    ];
    addresses.into_iter().map(|s| s.to_lowercase()).collect()
}