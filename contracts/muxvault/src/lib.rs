#![no_std]

use soroban_sdk::contract;

mod access;
mod errors;
mod events;
mod pausable;
mod policy;
mod proposals;
mod storage;
mod types;
mod vault;

#[contract]
pub struct MuxVaultContract;
