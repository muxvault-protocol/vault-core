#![allow(dead_code)]

use soroban_sdk::Env;

use crate::errors::VaultError;
use crate::types::VaultConfig;

pub fn require_not_paused(config: &VaultConfig) -> Result<(), VaultError> {
    if config.paused {
        Err(VaultError::VaultPaused)
    } else {
        Ok(())
    }
}

pub fn set_paused(env: &Env, config: &mut VaultConfig, paused: bool) -> Result<(), VaultError> {
    if paused && config.paused {
        return Err(VaultError::AlreadyPaused);
    }
    if !paused && !config.paused {
        return Err(VaultError::NotPaused);
    }
    config.paused = paused;
    crate::storage::set_config(env, config);
    Ok(())
}
