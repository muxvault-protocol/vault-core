# Security Policy

## UNAUDITED SOFTWARE

**This contract has not been audited.** It is experimental software provided under the MIT license with no warranty. Do not use it to custody real funds without a professional security audit.

## Threat Model

MuxVault Vault Core is a Soroban smart contract that enforces programmatic outflow controls on pooled Stellar Asset Contract (SAC) balances. The security model covers:

**In scope:**

- M-of-N multisig governance for all administrative actions (adding/removing admins, role grants, policy changes, unpausing).
- Per-operator spending policies with per-transaction and rolling-window limits.
- Destination allowlisting for sweep operations (mandatory) and payouts (configurable).
- Replay protection via unique 32-byte payout IDs stored permanently in persistent storage.
- Emergency pause by any admin or guardian, halting all outflows. Unpause requires a full multisig proposal.
- Checks-Effects-Interactions ordering to prevent reentrancy-style issues.
- Checked arithmetic on all token amounts, timestamps, and counters.
- TTL management ensuring critical state (payout records, spend windows) cannot be evicted and replayed.

**Out of scope for v0.1:**

- Contract upgradeability (CAP-85 Wasm upgrades are not implemented).
- Delegated authorization (CAP-71 `__check_auth` is not implemented).
- Post-quantum key recovery (CAP-87 ML-DSA is not implemented).
- Off-chain indexing of CAP-84 muxed address deposits.
- Frontend, API, or off-chain infrastructure security.

## Responsible Disclosure

If you discover a security vulnerability, please report it privately. Do not open a public GitHub issue.

**Contact:** Open a private security advisory via GitHub's "Security" tab on this repository, or email the repository maintainers directly.

Please include:

- A description of the vulnerability.
- Steps to reproduce or a proof of concept.
- The potential impact.

We will acknowledge receipt within 48 hours and aim to provide an initial assessment within 5 business days.
