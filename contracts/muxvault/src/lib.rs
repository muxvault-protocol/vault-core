#![no_std]

use soroban_sdk::contract;

mod errors;
mod events;
mod types;

#[contract]
pub struct MuxVaultContract;
