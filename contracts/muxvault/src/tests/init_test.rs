use soroban_sdk::{testutils::Address as _, vec, Address};

use crate::types::Role;
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

use super::setup_env;

#[test]
fn test_valid_deploy() {
    let env = setup_env();
    let (_, client, _admins) = super::deploy_default(&env);
    let config = client.get_config();
    assert_eq!(config.admins.len(), 3);
    assert_eq!(config.threshold, 2);
    assert_eq!(config.proposal_ttl_secs, 3600);
    assert!(!config.paused);
    assert_eq!(config.next_proposal_id, 1);
    assert_eq!(config.executed_payout_count, 0);
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_empty_admins() {
    let env = setup_env();
    let admins: soroban_sdk::Vec<Address> = vec![&env];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_too_many_admins() {
    let env = setup_env();
    let mut admins = soroban_sdk::Vec::new(&env);
    for _ in 0..11 {
        admins.push_back(Address::generate(&env));
    }
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_duplicate_admins() {
    let env = setup_env();
    let admin = Address::generate(&env);
    let admins = vec![&env, admin.clone(), admin.clone()];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_invalid_threshold_zero() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    env.register(
        MuxVaultContract,
        (
            admins,
            0u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_invalid_threshold_exceeds_admins() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    env.register(
        MuxVaultContract,
        (
            admins,
            5u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_invalid_proposal_ttl_too_low() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            100u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_invalid_proposal_ttl_too_high() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            1_000_000u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_duplicate_initial_operators() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    let op = Address::generate(&env);
    let ops = vec![&env, op.clone(), op.clone()];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            ops,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
}

#[test]
#[should_panic(expected = "Error(Contract")]
fn test_duplicate_initial_guardians() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    let g = Address::generate(&env);
    let guards = vec![&env, g.clone(), g.clone()];
    env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            guards,
        ),
    );
}

#[test]
fn test_dual_operator_and_guardian() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    let dual = Address::generate(&env);
    let ops = vec![&env, dual.clone()];
    let guards = vec![&env, dual.clone()];
    let contract_id = env.register(MuxVaultContract, (admins, 1u32, 3600u64, ops, guards));
    let client = MuxVaultContractClient::new(&env, &contract_id);
    assert!(client.has_role(&dual, &Role::Operator));
    assert!(client.has_role(&dual, &Role::Guardian));
}

#[test]
fn test_initial_roles_assigned() {
    let env = setup_env();
    let admins = vec![&env, Address::generate(&env)];
    let op = Address::generate(&env);
    let guard = Address::generate(&env);
    let contract_id = env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![&env, op.clone()],
            vec![&env, guard.clone()],
        ),
    );
    let client = MuxVaultContractClient::new(&env, &contract_id);
    assert!(client.has_role(&op, &Role::Operator));
    assert!(client.has_role(&guard, &Role::Guardian));
    assert!(!client.has_role(&op, &Role::Guardian));
    assert!(!client.has_role(&guard, &Role::Operator));
}
