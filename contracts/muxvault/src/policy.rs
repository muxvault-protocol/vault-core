#![allow(dead_code)]

use soroban_sdk::{Address, Env};

use crate::errors::VaultError;
use crate::storage;
use crate::types::OperatorPolicy;

pub fn validate_policy(policy: &OperatorPolicy) -> Result<(), VaultError> {
    if policy.per_tx_limit <= 0
        || policy.window_limit < policy.per_tx_limit
        || policy.window_secs == 0
    {
        return Err(VaultError::InvalidPolicy);
    }
    Ok(())
}

pub fn consume_spend_window(
    env: &Env,
    operator: &Address,
    asset: &Address,
    amount: i128,
    policy: &OperatorPolicy,
) -> Result<(), VaultError> {
    let now = env.ledger().timestamp();
    let mut window =
        storage::get_spend_window(env, operator, asset).unwrap_or(crate::types::SpendWindow {
            window_start: now,
            spent_in_window: 0,
        });

    let window_end = window
        .window_start
        .checked_add(policy.window_secs)
        .ok_or(VaultError::ArithmeticOverflow)?;

    if now >= window_end {
        window.window_start = now;
        window.spent_in_window = 0;
    }

    let new_spent = window
        .spent_in_window
        .checked_add(amount)
        .ok_or(VaultError::ArithmeticOverflow)?;

    if new_spent > policy.window_limit {
        return Err(VaultError::ExceedsWindowLimit);
    }

    window.spent_in_window = new_spent;
    storage::set_spend_window(env, operator, asset, &window);
    Ok(())
}
