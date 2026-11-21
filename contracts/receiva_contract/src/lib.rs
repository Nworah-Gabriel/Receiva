#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token::TokenClient, Address, Env, Symbol};

const RECEIVABLE_KEY: Symbol = symbol_short!("RECV");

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
    pub amount: i128,
    pub due_ledger: u32,
    pub status: ReceivableStatus,
}

#[contract]
pub struct ReceivaContract;

#[contractimpl]
impl ReceivaContract {
    /// Buyer creates a receivable, naming the supplier, amount and due ledger.
    pub fn create_receivable(
        env: Env,
        buyer: Address,
        supplier: Address,
        amount: i128,
        due_ledger: u32,
    ) -> u32 {
        buyer.require_auth();
        assert!(amount > 0, "amount must be positive");

        let id = env.storage().instance().get(&RECEIVABLE_KEY).unwrap_or(0u32) + 1;
        let receivable = Receivable {
            buyer: buyer.clone(),
            supplier: supplier.clone(),
            amount,
            due_ledger,
            status: ReceivableStatus::Created,
        };
        env.storage().instance().set(&id, &receivable);
        env.storage().instance().set(&RECEIVABLE_KEY, &id);
        id
    }

    /// Supplier confirms the receivable (accepts the debt claim).
    pub fn confirm_receivable(env: Env, id: u32, supplier: Address) {
        supplier.require_auth();
        let mut receivable: Receivable = env.storage().instance().get(&id).unwrap();
        assert!(receivable.supplier == supplier, "not the supplier");
        assert!(receivable.status == ReceivableStatus::Created, "invalid status");
        receivable.status = ReceivableStatus::Confirmed;
        env.storage().instance().set(&id, &receivable);
    }

    /// Buyer settles on or after the due ledger. Transfers USDC from buyer
    /// to supplier via the SAC token contract, then marks the receivable Settled.
    pub fn settle_receivable(env: Env, id: u32, buyer: Address, token: Address) {
        buyer.require_auth();
        let mut receivable: Receivable = env.storage().instance().get(&id).unwrap();
        assert!(receivable.buyer == buyer, "not the buyer");
        assert!(receivable.status == ReceivableStatus::Confirmed, "not confirmed yet");
        assert!(env.ledger().sequence() >= receivable.due_ledger, "not due yet");

        // Real USDC movement: buyer -> supplier.
        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&receivable.buyer, &receivable.supplier, &receivable.amount);

        receivable.status = ReceivableStatus::Settled;
        env.storage().instance().set(&id, &receivable);
    }

    /// Read a receivable by id.
    pub fn get_receivable(env: Env, id: u32) -> Receivable {
        env.storage().instance().get(&id).unwrap()
    }
}

mod test;
