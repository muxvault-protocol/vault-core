#![allow(dead_code)]

use soroban_sdk::Address;

use crate::types::{Role, VaultConfig};

pub fn is_admin(config: &VaultConfig, caller: &Address) -> bool {
    for i in 0..config.admins.len() {
        if config.admins.get(i) == Some(caller.clone()) {
            return true;
        }
    }
    false
}

pub fn require_admin(
    config: &VaultConfig,
    caller: &Address,
) -> Result<(), crate::errors::VaultError> {
    if !is_admin(config, caller) {
        return Err(crate::errors::VaultError::Unauthorized);
    }
    Ok(())
}

pub fn require_role_or_admin(
    env: &soroban_sdk::Env,
    config: &VaultConfig,
    caller: &Address,
    role: Role,
) -> Result<(), crate::errors::VaultError> {
    if is_admin(config, caller) || crate::storage::has_role(env, caller, role) {
        Ok(())
    } else {
        Err(crate::errors::VaultError::Unauthorized)
    }
}

pub fn count_active_approvals(config: &VaultConfig, approvals: &soroban_sdk::Vec<Address>) -> u32 {
    let mut count: u32 = 0;
    for i in 0..approvals.len() {
        let addr = approvals.get(i).expect("approval index");
        if is_admin(config, &addr) {
            count += 1;
        }
    }
    count
}

pub fn has_duplicate(addrs: &soroban_sdk::Vec<Address>) -> bool {
    for i in 0..addrs.len() {
        let a = addrs.get(i).expect("index");
        for j in (i + 1)..addrs.len() {
            if addrs.get(j) == Some(a.clone()) {
                return true;
            }
        }
    }
    false
}
