#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token::TokenClient, Address, BytesN, Env, Symbol,
};

const RECEIVABLE_KEY: Symbol = symbol_short!("RECV");
const ADMIN_KEY: Symbol = symbol_short!("ADMIN");

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceivableStatus {
    Created,
    Confirmed,
    Settled,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Receivable {
    pub buyer: Address,
    pub supplier: Address,
    pub token: Address,
    pub amount: i128,
    pub due_ledger: u32,
    pub status: ReceivableStatus,
}

#[contract]
pub struct ReceivaContract;

#[contractimpl]
impl ReceivaContract {
    /// One-time initializer. Sets the admin who can upgrade the contract.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN_KEY) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&ADMIN_KEY, &admin);
    }

    /// Replace the contract WASM. Only the admin can call this.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = env.storage().instance().get(&ADMIN_KEY).expect("not initialized");
        admin.require_auth();
        env.deployer().update_current_contract(soroban_sdk::ContractExecutable::Wasm(new_wasm_hash));
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&ADMIN_KEY).expect("not initialized")
    }

    pub fn create_receivable(
        env: Env,
        buyer: Address,
        supplier: Address,
        token: Address,
        amount: i128,
        due_ledger: u32,
    ) -> u32 {
        buyer.require_auth();
        assert!(amount > 0, "amount must be positive");

        let id = env.storage().instance().get(&RECEIVABLE_KEY).unwrap_or(0u32) + 1;
        let receivable = Receivable {
            buyer: buyer.clone(),
            supplier: supplier.clone(),
            token,
            amount,
            due_ledger,
            status: ReceivableStatus::Created,
        };
        env.storage().instance().set(&id, &receivable);
        env.storage().instance().set(&RECEIVABLE_KEY, &id);
        id
    }

    pub fn confirm_receivable(env: Env, id: u32, supplier: Address) {
        supplier.require_auth();
        let mut receivable: Receivable = env.storage().instance().get(&id).unwrap();
        assert!(receivable.supplier == supplier, "not the supplier");
        assert!(receivable.status == ReceivableStatus::Created, "invalid status");
        receivable.status = ReceivableStatus::Confirmed;
        env.storage().instance().set(&id, &receivable);
    }

    pub fn settle_receivable(env: Env, id: u32, buyer: Address) {
        buyer.require_auth();
        let mut receivable: Receivable = env.storage().instance().get(&id).unwrap();
        assert!(receivable.buyer == buyer, "not the buyer");
        assert!(receivable.status == ReceivableStatus::Confirmed, "not confirmed yet");
        assert!(env.ledger().sequence() >= receivable.due_ledger, "not due yet");

        let token_client = TokenClient::new(&env, &receivable.token);
        token_client.transfer(&receivable.buyer, &receivable.supplier, &receivable.amount);

        receivable.status = ReceivableStatus::Settled;
        env.storage().instance().set(&id, &receivable);
    }

    pub fn get_receivable(env: Env, id: u32) -> Receivable {
        env.storage().instance().get(&id).unwrap()
    }
}

mod test;
