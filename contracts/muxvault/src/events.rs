#![allow(dead_code)]

use soroban_sdk::{contractevent, Address, BytesN};

use crate::types::Role;

#[contractevent]
pub struct VaultInitialized {
    pub admin_count: u32,
    pub threshold: u32,
    pub proposal_ttl_secs: u64,
}

#[contractevent]
pub struct PayoutExecuted {
    #[topic]
    pub asset: Address,
    #[topic]
    pub operator: Address,
    pub to: Address,
    pub amount: i128,
    pub sub_account_id: u64,
    pub payout_id: BytesN<32>,
}

#[contractevent]
pub struct SweepExecuted {
    #[topic]
    pub asset: Address,
    #[topic]
    pub operator: Address,
    pub to: Address,
    pub amount: i128,
    pub payout_id: BytesN<32>,
}

#[contractevent]
pub struct VaultPaused {
    #[topic]
    pub caller: Address,
    pub paused_at: u64,
}

#[contractevent]
pub struct VaultUnpaused {
    #[topic]
    pub proposal_id: u64,
    pub unpaused_at: u64,
}

#[contractevent]
pub struct ProposalCreated {
    #[topic]
    pub proposal_id: u64,
    #[topic]
    pub proposer: Address,
    pub expires_at: u64,
}

#[contractevent]
pub struct ProposalApproved {
    #[topic]
    pub proposal_id: u64,
    #[topic]
    pub approver: Address,
    pub approval_count: u32,
}

#[contractevent]
pub struct ProposalExecuted {
    #[topic]
    pub proposal_id: u64,
    #[topic]
    pub executor: Address,
    pub executed_at: u64,
}

#[contractevent]
pub struct ProposalPruned {
    #[topic]
    pub proposal_id: u64,
    pub pruned_at: u64,
}

#[contractevent]
pub struct AdminUpdated {
    #[topic]
    pub admin: Address,
    pub added: bool,
}

#[contractevent]
pub struct ThresholdUpdated {
    pub new_threshold: u32,
}

#[contractevent]
pub struct RoleUpdated {
    #[topic]
    pub account: Address,
    pub role: Role,
    pub granted: bool,
}

#[contractevent]
pub struct PolicyUpdated {
    #[topic]
    pub operator: Address,
    #[topic]
    pub asset: Address,
    pub active: bool,
    pub per_tx_limit: i128,
    pub window_limit: i128,
    pub window_secs: u64,
    pub require_allowlist: bool,
}

#[contractevent]
pub struct AllowlistUpdated {
    #[topic]
    pub asset: Address,
    #[topic]
    pub destination: Address,
    pub allowed: bool,
}
