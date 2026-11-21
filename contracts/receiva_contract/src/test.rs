#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};

#[test]
fn test_full_flow() {
    let env = Env::default();
    env.mock_all_auths();

    let buyer = Address::generate(&env);
    let supplier = Address::generate(&env);

    // Deploy a mock Stellar Asset Contract to act as USDC.
    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin.clone());
    let token_id = sac.address();
    let token_admin_client = StellarAssetClient::new(&env, &token_id);
    token_admin_client.mint(&buyer, &10_000_000);

    let contract_id = env.register(ReceivaContract, ());
    let client = ReceivaContractClient::new(&env, &contract_id);

    // 1. Buyer creates a receivable due at ledger 100.
    let id = client.create_receivable(&buyer, &supplier, &10_000_000, &100);
    assert_eq!(id, 1);

    let r = client.get_receivable(&id);
    assert_eq!(r.status, ReceivableStatus::Created);
    assert_eq!(r.amount, 10_000_000);

    // 2. Supplier confirms.
    client.confirm_receivable(&id, &supplier);
    let r = client.get_receivable(&id);
    assert_eq!(r.status, ReceivableStatus::Confirmed);

    // 3. Advance to due ledger and settle with real USDC transfer.
    env.ledger().set_sequence_number(100);
    client.settle_receivable(&id, &buyer, &token_id);

    let r = client.get_receivable(&id);
    assert_eq!(r.status, ReceivableStatus::Settled);

    // Supplier received the USDC, buyer is empty.
    let token_client = TokenClient::new(&env, &token_id);
    assert_eq!(token_client.balance(&supplier), 10_000_000);
    assert_eq!(token_client.balance(&buyer), 0);
}

#[test]
#[should_panic(expected = "not due yet")]
fn test_settle_before_due_panics() {
    let env = Env::default();
    env.mock_all_auths();

    let buyer = Address::generate(&env);
    let supplier = Address::generate(&env);
    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin.clone());
    let token_id = sac.address();

    let contract_id = env.register(ReceivaContract, ());
    let client = ReceivaContractClient::new(&env, &contract_id);

    let id = client.create_receivable(&buyer, &supplier, &10_000_000, &100);
    client.confirm_receivable(&id, &supplier);

    // Still at ledger 0, so settlement must fail.
    client.settle_receivable(&id, &buyer, &token_id);
}

#[test]
#[should_panic(expected = "not the supplier")]
fn test_wrong_supplier_cannot_confirm() {
    let env = Env::default();
    env.mock_all_auths();

    let buyer = Address::generate(&env);
    let supplier = Address::generate(&env);
    let impostor = Address::generate(&env);
    let contract_id = env.register(ReceivaContract, ());
    let client = ReceivaContractClient::new(&env, &contract_id);

    let id = client.create_receivable(&buyer, &supplier, &10_000_000, &100);
    client.confirm_receivable(&id, &impostor);
}
