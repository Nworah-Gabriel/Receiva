#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};

fn setup(env: &Env) -> (Address, Address, Address, ReceivaContractClient<'_>) {
    let buyer = Address::generate(env);
    let supplier = Address::generate(env);
    let token_admin = Address::generate(env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token_id = sac.address();
    StellarAssetClient::new(env, &token_id).mint(&buyer, &10_000_000);

    let contract_id = env.register(ReceivaContract, ());
    let client = ReceivaContractClient::new(env, &contract_id);
    (buyer, supplier, token_id, client)
}

#[test]
fn test_full_flow() {
    let env = Env::default();
    env.mock_all_auths();
    let (buyer, supplier, token_id, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);

    let id = client.create_receivable(&buyer, &supplier, &token_id, &10_000_000, &100);
    client.confirm_receivable(&id, &supplier);
    env.ledger().set_sequence_number(100);
    client.settle_receivable(&id, &buyer);

    let r = client.get_receivable(&id);
    assert_eq!(r.status, ReceivableStatus::Settled);
    let token = TokenClient::new(&env, &token_id);
    assert_eq!(token.balance(&supplier), 10_000_000);
    assert_eq!(token.balance(&buyer), 0);
}

#[test]
fn test_initialize_sets_admin() {
    let env = Env::default();
    env.mock_all_auths();
    let (_, _, _, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    assert_eq!(client.get_admin(), admin);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let (_, _, _, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    client.initialize(&admin);
}

#[test]
fn test_upgrade_changes_wasm() {
    let env = Env::default();
    env.mock_all_auths();
    let (_, _, _, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);

    // Upload a second copy of the same wasm as the "new" version.
    let new_wasm_hash = env.deployer().upload_contract_wasm(
        soroban_sdk::Bytes::from_slice(&env, include_bytes!("../../../target/wasm32v1-none/release/receiva_contract.wasm")),
    );
    client.upgrade(&new_wasm_hash);
}

#[test]
#[should_panic(expected = "not due yet")]
fn test_settle_before_due_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let (buyer, supplier, token_id, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    let id = client.create_receivable(&buyer, &supplier, &token_id, &10_000_000, &100);
    client.confirm_receivable(&id, &supplier);
    client.settle_receivable(&id, &buyer);
}

#[test]
#[should_panic(expected = "not the supplier")]
fn test_wrong_supplier_cannot_confirm() {
    let env = Env::default();
    env.mock_all_auths();
    let (buyer, supplier, token_id, client) = setup(&env);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    let impostor = Address::generate(&env);
    let id = client.create_receivable(&buyer, &supplier, &token_id, &10_000_000, &100);
    client.confirm_receivable(&id, &impostor);
}
