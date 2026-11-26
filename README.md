# Receiva

A Stellar-based accounts receivable tokenization tool that enables suppliers of small and medium enterprises in Nigeria and Ghana to obtain USDC liquidity support from buyers before payment is due.

## Problem

SMEs in Nigeria and Ghana face delayed payments from large buyers, causing cash flow strain. Traditional banks are unwilling to provide short-term financing to these suppliers. Receiva tokenizes confirmed accounts receivable on-chain, allowing suppliers to obtain short-term USDC loans at low cost.

## How It Uses Stellar

- **Soroban Smart Contracts** — create and manage tokenized receivables
- **USDC Stablecoin** — settlement asset, transferred via the Stellar Asset Contract (SAC)
- **On-chain workflow** — buyer confirms receivable → supplier confirms → smart contract transfers USDC at maturity

## Contract Flow

1. Buyer creates a receivable (supplier, amount, due ledger)
2. Supplier confirms the receivable
3. On maturity, buyer settles and USDC moves from buyer to supplier via `TokenClient::transfer`

## Testnet Deployment

- **Contract ID:** `CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P`
- **Network:** Testnet
- **Stellar Lab:** https://lab.stellar.org/r/testnet/contract/CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P
- **Deploy tx:** https://stellar.expert/explorer/testnet/tx/ae02e94bee0e12c329ffe25d632f5eb2aa16a6caf7c26fb0106154840643d66d

## Initialize (run once after deploy)

```bash
stellar contract invoke \
  --id CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P \
  --source test \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS>
```

## End-to-End Invocation (Testnet)

```bash
# 1. Create a receivable (buyer -> supplier, 10 USDC, due at ledger 100)
stellar contract invoke \
  --id CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P \
  --source test \
  --network testnet \
  -- create_receivable \
  --buyer <BUYER_ADDRESS> \
  --supplier <SUPPLIER_ADDRESS> \
  --token <USDC_SAC_ADDRESS> \
  --amount 100000000 \
  --due_ledger 100

# 2. Supplier confirms
stellar contract invoke \
  --id CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P \
  --source test \
  --network testnet \
  -- confirm_receivable \
  --id 1 \
  --supplier <SUPPLIER_ADDRESS>

# 3. Read the receivable
stellar contract invoke \
  --id CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P \
  --source test \
  --network testnet \
  -- get_receivable \
  --id 1

# 4. Settle at maturity (transfers USDC buyer -> supplier)
stellar contract invoke \
  --id CDX3LALF2BFCIVJN5ZVXMOA74GKC26EZEQ4YK6425RRDHDDLHKR3AL2P \
  --source test \
  --network testnet \
  -- settle_receivable \
  --id 1 \
  --buyer <BUYER_ADDRESS>
```

## Tech Stack

- Soroban smart contracts (Rust)
- Stellar CLI
- USDC via Stellar Asset Contract (SAC)
