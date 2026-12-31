use adapter_memory::{MemoryStore, contract};

#[test]
fn the_store_meets_the_contract() {
    contract::check(MemoryStore::default);
}
