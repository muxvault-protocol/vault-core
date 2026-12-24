<p align="center">
  <img src="assets/logo.svg" alt="MuxVault" width="160" />
</p>

<h1 align="center">MuxVault Protocol - Vault Core</h1>

<p align="center">
  <a href="https://github.com/muxvault-protocol/vault-core/actions/workflows/ci.yml">
    <img src="https://github.com/muxvault-protocol/vault-core/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" />
  </a>
</p>

MuxVault is an on-chain Soroban smart contract for pooled Stellar Asset Contract (SAC) custody with programmable outflows. The contract governs treasury operations at its base `C...` address.

## Architecture

MuxVault uses the CAP-84 muxed account model for inbound attribution:

- **Off-chain attribution**: External systems assign virtual sub-accounts via CAP-84 `W...` muxed addresses. Incoming XLM or SAC transfers land at the contract's base `C...` address. The muxed `W...` wrapper is a memo-like routing hint processed by off-chain indexers, not by this contract.
- **On-chain outflow security**: The contract enforces M-of-N multisig governance, operator spending policies with per-transaction and rolling-window limits, destination allowlisting, replay protection via unique payout IDs, and an emergency pause mechanism.

Passive CAP-84 `W...` deposits do not invoke this contract and do not create on-chain per-customer balances. The contract manages pooled custody and programmable outflows only.

## Quick Start

```bash
# Verify toolchain
./scripts/doctor.sh

# Run all tests
cargo test --locked

# Build Wasm artifact
stellar contract build

# Deploy to Testnet (zero real funds)
./scripts/bootstrap-testnet.sh
```

## Contract Entrypoints

| Function | Access | Description |
|---|---|---|
| `payout` | Operator | Execute a customer payout with sub-account ID and replay protection |
| `sweep` | Operator | Sweep funds to an allowlisted destination (always requires allowlist) |
| `pause` | Admin or Guardian | Emergency pause halting all outflows |
| `propose_action` | Admin | Create a governance proposal (add/remove admin, set threshold, grant/revoke roles, set/remove policy, set allowlist, unpause) |
| `approve_proposal` | Admin | Approve a pending proposal |
| `execute_proposal` | Admin | Execute a proposal that has met the approval threshold |
| `prune_proposal` | Permissionless | Remove an executed or expired proposal |
| `bump_instance_ttl` | Permissionless | Extend contract instance TTL |
| `bump_payout_ttl` | Permissionless | Extend a payout record's persistent TTL |
| `get_config` | View | Read vault configuration |
| `has_role` | View | Check if an address holds a role |
| `get_policy` | View | Read an operator's spending policy for an asset |
| `get_spend_window` | View | Read an operator's current rolling spend window |
| `is_allowlisted` | View | Check if a destination is allowlisted for an asset |
| `get_proposal` | View | Read a proposal by ID |
| `get_executed_payout` | View | Read a payout record by ID |

## Tech Stack

- Rust 1.91.1, Edition 2021
- soroban-sdk 30.1.0
- Build target: wasm32v1-none
- stellar-cli >= 30.1.0

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup, branch workflow, and verification commands.

## Security

This software is **unaudited**. See [SECURITY.md](SECURITY.md) for the threat model and responsible disclosure process.

## License

[MIT](LICENSE)
