use soroban_sdk::{
    testutils::{Address as _, Ledger},
    vec, Address, BytesN, Env,
};

use crate::errors::VaultError;
use crate::types::{OperatorPolicy, ProposalAction};
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

#[test]
fn test_bump_instance_ttl() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(
        MuxVaultContract,
        (
            vec![&env, admin.clone()],
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(&env, &contract_id);

    client.bump_instance_ttl();
}

#[test]
fn test_bump_payout_ttl_existing() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let dest = Address::generate(&env);

    let contract_id = env.register(
        MuxVaultContract,
        (
            vec![&env, admin.clone()],
            1u32,
            3600u64,
            vec![&env, operator.clone()],
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let asset_id = sac.address();
    let sac_client = soroban_sdk::token::StellarAssetClient::new(&env, &asset_id);
    sac_client.mint(&contract_id, &10_000_000_000i128);

    let policy = OperatorPolicy {
        per_tx_limit: 1_000_000_000,
        window_limit: 5_000_000_000,
        window_secs: 3600,
        require_allowlist: false,
    };
    let pid = client.propose_action(
        &admin,
        &ProposalAction::SetPolicy(operator.clone(), asset_id.clone(), policy),
    );
    client.execute_proposal(&admin, &pid);

    let payout_id = BytesN::from_array(&env, &[1u8; 32]);
    client.payout(&operator, &asset_id, &dest, &100i128, &1u64, &payout_id);

    client.bump_payout_ttl(&payout_id);
}

#[test]
fn test_bump_payout_ttl_missing() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(
        MuxVaultContract,
        (
            vec![&env, admin.clone()],
            1u32,
            3600u64,
            vec![&env] as soroban_sdk::Vec<Address>,
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(&env, &contract_id);

    let payout_id = BytesN::from_array(&env, &[99u8; 32]);
    let result = client.try_bump_payout_ttl(&payout_id);
    assert_eq!(result, Err(Ok(VaultError::PayoutNotFound)));
}

#[test]
fn test_persistent_ttl_after_ledger_advance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let dest = Address::generate(&env);

    let contract_id = env.register(
        MuxVaultContract,
        (
            vec![&env, admin.clone()],
            1u32,
            3600u64,
            vec![&env, operator.clone()],
            vec![&env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let asset_id = sac.address();
    let sac_client = soroban_sdk::token::StellarAssetClient::new(&env, &asset_id);
    sac_client.mint(&contract_id, &10_000_000_000i128);

    let policy = OperatorPolicy {
        per_tx_limit: 1_000_000_000,
        window_limit: 5_000_000_000,
        window_secs: 3600,
        require_allowlist: false,
    };
    let pid = client.propose_action(
        &admin,
        &ProposalAction::SetPolicy(operator.clone(), asset_id.clone(), policy),
    );
    client.execute_proposal(&admin, &pid);

    let payout_id = BytesN::from_array(&env, &[2u8; 32]);
    client.payout(&operator, &asset_id, &dest, &100i128, &1u64, &payout_id);

    env.ledger().with_mut(|li| {
        li.sequence_number += 50_000;
    });

    client.bump_payout_ttl(&payout_id);
    client.bump_instance_ttl();
}
