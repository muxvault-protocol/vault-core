use soroban_sdk::{testutils::Address as _, vec, Address, BytesN, Env};

use crate::errors::VaultError;
use crate::types::{OperatorPolicy, ProposalAction};
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

fn setup_payout_env(
    env: &Env,
) -> (
    Address,
    MuxVaultContractClient<'_>,
    Address,
    Address,
    Address,
    Address,
) {
    env.mock_all_auths();

    let admin = Address::generate(env);
    let operator = Address::generate(env);
    let guardian = Address::generate(env);
    let dest = Address::generate(env);

    let admins = vec![env, admin.clone()];
    let contract_id = env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![env, operator.clone()],
            vec![env, guardian.clone()],
        ),
    );
    let client = MuxVaultContractClient::new(env, &contract_id);

    let token_admin = Address::generate(env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let asset_id = sac.address();
    let sac_client = soroban_sdk::token::StellarAssetClient::new(env, &asset_id);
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

    let pid2 = client.propose_action(
        &admin,
        &ProposalAction::SetAllowlist(asset_id.clone(), dest.clone(), true),
    );
    client.execute_proposal(&admin, &pid2);

    (contract_id, client, admin, operator, asset_id, dest)
}

#[test]
fn test_payout_success() {
    let env = Env::default();
    let (contract_id, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[1u8; 32]);
    client.payout(
        &operator,
        &asset,
        &dest,
        &500_000_000i128,
        &1u64,
        &payout_id,
    );

    let record = client.get_executed_payout(&payout_id).unwrap();
    assert_eq!(record.amount, 500_000_000);
    assert_eq!(record.sub_account_id, 1);

    let token_client = soroban_sdk::token::Client::new(&env, &asset);
    assert_eq!(token_client.balance(&dest), 500_000_000);
    assert_eq!(token_client.balance(&contract_id), 9_500_000_000);

    let config = client.get_config();
    assert_eq!(config.executed_payout_count, 1);
}

#[test]
fn test_payout_duplicate_id_rejected() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[2u8; 32]);
    client.payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);

    let result = client.try_payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::DuplicatePayoutId)));
}

#[test]
fn test_payout_zero_sub_account_rejected() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[3u8; 32]);
    let result = client.try_payout(&operator, &asset, &dest, &100i128, &0u64, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::InvalidSubAccountId)));
}

#[test]
fn test_payout_exceeds_per_tx_limit() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[4u8; 32]);
    let result = client.try_payout(
        &operator,
        &asset,
        &dest,
        &1_000_000_001i128,
        &1u64,
        &payout_id,
    );
    assert_eq!(result, Err(Ok(VaultError::ExceedsTxLimit)));
}

#[test]
fn test_payout_non_operator_rejected() {
    let env = Env::default();
    let (_cid, client, _admin, _operator, asset, dest) = setup_payout_env(&env);

    let outsider = Address::generate(&env);
    let payout_id = BytesN::from_array(&env, &[5u8; 32]);
    let result = client.try_payout(&outsider, &asset, &dest, &100i128, &1u64, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::Unauthorized)));
}

#[test]
fn test_sweep_success() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[6u8; 32]);
    client.sweep(&operator, &asset, &dest, &500_000_000i128, &payout_id);

    let record = client.get_executed_payout(&payout_id).unwrap();
    assert_eq!(record.sub_account_id, 0);

    let token_client = soroban_sdk::token::Client::new(&env, &asset);
    assert_eq!(token_client.balance(&dest), 500_000_000);
}

#[test]
fn test_sweep_requires_allowlist_always() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, _dest) = setup_payout_env(&env);

    let non_allowlisted = Address::generate(&env);
    let payout_id = BytesN::from_array(&env, &[7u8; 32]);
    let result = client.try_sweep(&operator, &asset, &non_allowlisted, &100i128, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::DestinationNotAllowed)));
}

#[test]
fn test_duplicate_payout_id_across_payout_and_sweep() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[8u8; 32]);
    client.payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);

    let result = client.try_sweep(&operator, &asset, &dest, &100i128, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::DuplicatePayoutId)));
}

#[test]
fn test_payout_exact_per_tx_limit() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[9u8; 32]);
    client.payout(
        &operator,
        &asset,
        &dest,
        &1_000_000_000i128,
        &1u64,
        &payout_id,
    );

    let record = client.get_executed_payout(&payout_id).unwrap();
    assert_eq!(record.amount, 1_000_000_000);
}

#[test]
fn test_payout_invalid_amount() {
    let env = Env::default();
    let (_cid, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[10u8; 32]);
    let result = client.try_payout(&operator, &asset, &dest, &0i128, &1u64, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::InvalidAmount)));

    let payout_id2 = BytesN::from_array(&env, &[11u8; 32]);
    let result2 = client.try_payout(&operator, &asset, &dest, &-1i128, &1u64, &payout_id2);
    assert_eq!(result2, Err(Ok(VaultError::InvalidAmount)));
}

#[test]
fn test_payout_auth_verified() {
    let env = Env::default();
    env.mock_all_auths();
    let (_contract_id, client, _admin, operator, asset, dest) = setup_payout_env(&env);

    let payout_id = BytesN::from_array(&env, &[12u8; 32]);
    client.payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);

    let auths = env.auths();
    let has_operator_auth = auths.iter().any(|(addr, _)| *addr == operator);
    assert!(has_operator_auth);
}
