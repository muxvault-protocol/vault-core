#![allow(dead_code)]

use soroban_sdk::{token, Address, BytesN, Env};

use crate::errors::VaultError;
use crate::events;
use crate::pausable;
use crate::policy;
use crate::storage;
use crate::types::{OutflowKind, PayoutRecord, Role};

pub fn payout(
    env: &Env,
    operator: &Address,
    asset: &Address,
    to: &Address,
    amount: i128,
    sub_account_id: u64,
    payout_id: &BytesN<32>,
) -> Result<(), VaultError> {
    operator.require_auth();

    let mut config = storage::get_config(env);
    pausable::require_not_paused(&config)?;

    if !storage::has_role(env, operator, Role::Operator) {
        return Err(VaultError::Unauthorized);
    }
    if amount <= 0 {
        return Err(VaultError::InvalidAmount);
    }
    if sub_account_id == 0 {
        return Err(VaultError::InvalidSubAccountId);
    }
    if storage::has_executed_payout(env, payout_id) {
        return Err(VaultError::DuplicatePayoutId);
    }

    let op_policy = storage::get_policy(env, operator, asset).ok_or(VaultError::PolicyNotFound)?;

    if amount > op_policy.per_tx_limit {
        return Err(VaultError::ExceedsTxLimit);
    }
    if op_policy.require_allowlist && !storage::is_allowlisted(env, asset, to) {
        return Err(VaultError::DestinationNotAllowed);
    }

    policy::consume_spend_window(env, operator, asset, amount, &op_policy)?;

    let now = env.ledger().timestamp();
    let record = PayoutRecord {
        kind: OutflowKind::Payout,
        asset: asset.clone(),
        operator: operator.clone(),
        destination: to.clone(),
        amount,
        sub_account_id,
        executed_at: now,
    };
    storage::set_executed_payout(env, payout_id, &record);

    config.executed_payout_count = config
        .executed_payout_count
        .checked_add(1)
        .ok_or(VaultError::ArithmeticOverflow)?;
    storage::set_config(env, &config);
    storage::extend_instance_ttl(env);

    events::PayoutExecuted {
        asset: asset.clone(),
        operator: operator.clone(),
        to: to.clone(),
        amount,
        sub_account_id,
        payout_id: payout_id.clone(),
    }
    .publish(env);

    token::Client::new(env, asset).transfer(&env.current_contract_address(), to, &amount);

    Ok(())
}

pub fn sweep(
    env: &Env,
    operator: &Address,
    asset: &Address,
    to: &Address,
    amount: i128,
    payout_id: &BytesN<32>,
) -> Result<(), VaultError> {
    operator.require_auth();

    let mut config = storage::get_config(env);
    pausable::require_not_paused(&config)?;

    if !storage::has_role(env, operator, Role::Operator) {
        return Err(VaultError::Unauthorized);
    }
    if amount <= 0 {
        return Err(VaultError::InvalidAmount);
    }
    if storage::has_executed_payout(env, payout_id) {
        return Err(VaultError::DuplicatePayoutId);
    }

    let op_policy = storage::get_policy(env, operator, asset).ok_or(VaultError::PolicyNotFound)?;

    if amount > op_policy.per_tx_limit {
        return Err(VaultError::ExceedsTxLimit);
    }
    if !storage::is_allowlisted(env, asset, to) {
        return Err(VaultError::DestinationNotAllowed);
    }

    policy::consume_spend_window(env, operator, asset, amount, &op_policy)?;

    let now = env.ledger().timestamp();
    let record = PayoutRecord {
        kind: OutflowKind::Sweep,
        asset: asset.clone(),
        operator: operator.clone(),
        destination: to.clone(),
        amount,
        sub_account_id: 0,
        executed_at: now,
    };
    storage::set_executed_payout(env, payout_id, &record);

    config.executed_payout_count = config
        .executed_payout_count
        .checked_add(1)
        .ok_or(VaultError::ArithmeticOverflow)?;
    storage::set_config(env, &config);
    storage::extend_instance_ttl(env);

    events::SweepExecuted {
        asset: asset.clone(),
        operator: operator.clone(),
        to: to.clone(),
        amount,
        payout_id: payout_id.clone(),
    }
    .publish(env);

    token::Client::new(env, asset).transfer(&env.current_contract_address(), to, &amount);

    Ok(())
}
