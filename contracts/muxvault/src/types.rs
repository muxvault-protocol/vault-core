#![allow(dead_code)]

use soroban_sdk::{contracttype, Address, BytesN, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Role {
    Operator,
    Guardian,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultConfig {
    pub admins: Vec<Address>,
    pub threshold: u32,
    pub paused: bool,
    pub proposal_ttl_secs: u64,
    pub next_proposal_id: u64,
    pub executed_payout_count: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorPolicy {
    pub per_tx_limit: i128,
    pub window_limit: i128,
    pub window_secs: u64,
    pub require_allowlist: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpendWindow {
    pub window_start: u64,
    pub spent_in_window: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutflowKind {
    Payout,
    Sweep,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PayoutRecord {
    pub kind: OutflowKind,
    pub asset: Address,
    pub operator: Address,
    pub destination: Address,
    pub amount: i128,
    pub sub_account_id: u64,
    pub executed_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalAction {
    AddAdmin(Address),
    RemoveAdmin(Address),
    SetThreshold(u32),
    GrantRole(Address, Role),
    RevokeRole(Address, Role),
    SetPolicy(Address, Address, OperatorPolicy),
    RemovePolicy(Address, Address),
    SetAllowlist(Address, Address, bool),
    Unpause,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    pub action: ProposalAction,
    pub approvals: Vec<Address>,
    pub created_at: u64,
    pub expires_at: u64,
    pub executed: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Config,
    Role(Address, Role),
    Policy(Address, Address),
    SpendWindow(Address, Address),
    Allowlist(Address, Address),
    Proposal(u64),
    ExecutedPayout(BytesN<32>),
}
