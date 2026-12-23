#![allow(dead_code)]

use soroban_sdk::{BytesN, Env};

use crate::errors::VaultError;
use crate::types::{
    DataKey, OperatorPolicy, PayoutRecord, Proposal, Role, SpendWindow, VaultConfig,
};

pub const MAX_ADMINS: u32 = 10;
pub const MIN_PROPOSAL_TTL_SECS: u64 = 300;
pub const MAX_PROPOSAL_TTL_SECS: u64 = 604_800;
pub const INSTANCE_TTL_THRESHOLD: u32 = 120_960;
pub const INSTANCE_TTL_EXTEND_TO: u32 = 518_400;
pub const PERSISTENT_TTL_THRESHOLD: u32 = 120_960;
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 518_400;

fn clamped_ttl(env: &Env, threshold: u32, extend_to: u32) -> (u32, u32) {
    let max = env.storage().max_ttl();
    let et = if extend_to > max { max } else { extend_to };
    let th = if threshold > et { et } else { threshold };
    (th, et)
}

pub fn extend_instance_ttl(env: &Env) {
    let (th, et) = clamped_ttl(env, INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
    env.storage().instance().extend_ttl(th, et);
}

pub fn extend_persistent_ttl(env: &Env, key: &DataKey) {
    let (th, et) = clamped_ttl(env, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
    env.storage().persistent().extend_ttl(key, th, et);
}

pub fn get_config(env: &Env) -> VaultConfig {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .expect("config not initialized")
}

pub fn set_config(env: &Env, config: &VaultConfig) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn has_role(env: &Env, account: &soroban_sdk::Address, role: Role) -> bool {
    let key = DataKey::Role(account.clone(), role);
    env.storage().persistent().has(&key)
}

pub fn set_role(env: &Env, account: &soroban_sdk::Address, role: Role) {
    let key = DataKey::Role(account.clone(), role);
    env.storage().persistent().set(&key, &true);
    extend_persistent_ttl(env, &key);
}

pub fn remove_role(env: &Env, account: &soroban_sdk::Address, role: Role) {
    let key = DataKey::Role(account.clone(), role);
    env.storage().persistent().remove(&key);
}

pub fn get_policy(
    env: &Env,
    operator: &soroban_sdk::Address,
    asset: &soroban_sdk::Address,
) -> Option<OperatorPolicy> {
    let key = DataKey::Policy(operator.clone(), asset.clone());
    env.storage().persistent().get(&key)
}

pub fn set_policy(
    env: &Env,
    operator: &soroban_sdk::Address,
    asset: &soroban_sdk::Address,
    policy: &OperatorPolicy,
) {
    let key = DataKey::Policy(operator.clone(), asset.clone());
    env.storage().persistent().set(&key, policy);
    extend_persistent_ttl(env, &key);
}

pub fn remove_policy(env: &Env, operator: &soroban_sdk::Address, asset: &soroban_sdk::Address) {
    let key = DataKey::Policy(operator.clone(), asset.clone());
    env.storage().persistent().remove(&key);
}

pub fn get_spend_window(
    env: &Env,
    operator: &soroban_sdk::Address,
    asset: &soroban_sdk::Address,
) -> Option<SpendWindow> {
    let key = DataKey::SpendWindow(operator.clone(), asset.clone());
    env.storage().persistent().get(&key)
}

pub fn set_spend_window(
    env: &Env,
    operator: &soroban_sdk::Address,
    asset: &soroban_sdk::Address,
    window: &SpendWindow,
) {
    let key = DataKey::SpendWindow(operator.clone(), asset.clone());
    env.storage().persistent().set(&key, window);
    extend_persistent_ttl(env, &key);
}

pub fn is_allowlisted(
    env: &Env,
    asset: &soroban_sdk::Address,
    destination: &soroban_sdk::Address,
) -> bool {
    let key = DataKey::Allowlist(asset.clone(), destination.clone());
    env.storage().persistent().has(&key)
}

pub fn set_allowlist(
    env: &Env,
    asset: &soroban_sdk::Address,
    destination: &soroban_sdk::Address,
    allowed: bool,
) {
    let key = DataKey::Allowlist(asset.clone(), destination.clone());
    if allowed {
        env.storage().persistent().set(&key, &true);
        extend_persistent_ttl(env, &key);
    } else {
        env.storage().persistent().remove(&key);
    }
}

pub fn get_proposal(env: &Env, proposal_id: u64) -> Result<Proposal, VaultError> {
    let key = DataKey::Proposal(proposal_id);
    env.storage()
        .persistent()
        .get(&key)
        .ok_or(VaultError::ProposalNotFound)
}

pub fn set_proposal(env: &Env, proposal: &Proposal) {
    let key = DataKey::Proposal(proposal.id);
    env.storage().persistent().set(&key, proposal);
    extend_persistent_ttl(env, &key);
}

pub fn remove_proposal(env: &Env, proposal_id: u64) {
    let key = DataKey::Proposal(proposal_id);
    env.storage().persistent().remove(&key);
}

pub fn has_executed_payout(env: &Env, payout_id: &BytesN<32>) -> bool {
    let key = DataKey::ExecutedPayout(payout_id.clone());
    env.storage().persistent().has(&key)
}

pub fn set_executed_payout(env: &Env, payout_id: &BytesN<32>, record: &PayoutRecord) {
    let key = DataKey::ExecutedPayout(payout_id.clone());
    env.storage().persistent().set(&key, record);
    extend_persistent_ttl(env, &key);
}

pub fn get_executed_payout(env: &Env, payout_id: &BytesN<32>) -> Option<PayoutRecord> {
    let key = DataKey::ExecutedPayout(payout_id.clone());
    env.storage().persistent().get(&key)
}

pub fn bump_payout_ttl(env: &Env, payout_id: &BytesN<32>) -> Result<(), VaultError> {
    let key = DataKey::ExecutedPayout(payout_id.clone());
    if !env.storage().persistent().has(&key) {
        return Err(VaultError::PayoutNotFound);
    }
    extend_persistent_ttl(env, &key);
    Ok(())
}
