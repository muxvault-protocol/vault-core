use soroban_sdk::{testutils::Address as _, vec, Address, BytesN, Env};

use crate::errors::VaultError;
use crate::types::{OperatorPolicy, ProposalAction};
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

fn setup_pause_env(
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

    (contract_id, client, admin, operator, guardian, asset_id)
}

#[test]
fn test_guardian_pause() {
    let env = Env::default();
    let (_cid, client, _admin, _operator, guardian, _asset) = setup_pause_env(&env);

    client.pause(&guardian);
    let config = client.get_config();
    assert!(config.paused);
}

#[test]
fn test_admin_pause() {
    let env = Env::default();
    let (_cid, client, admin, _operator, _guardian, _asset) = setup_pause_env(&env);

    client.pause(&admin);
    let config = client.get_config();
    assert!(config.paused);
}

#[test]
fn test_unauthorized_pause() {
    let env = Env::default();
    let (_cid, client, _admin, _operator, _guardian, _asset) = setup_pause_env(&env);

    let outsider = Address::generate(&env);
    let result = client.try_pause(&outsider);
    assert_eq!(result, Err(Ok(VaultError::Unauthorized)));
}

#[test]
fn test_payout_blocked_while_paused() {
    let env = Env::default();
    let (_cid, client, _admin, operator, guardian, asset) = setup_pause_env(&env);

    client.pause(&guardian);

    let dest = Address::generate(&env);
    let payout_id = BytesN::from_array(&env, &[1u8; 32]);
    let result = client.try_payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::VaultPaused)));
}

#[test]
fn test_sweep_blocked_while_paused() {
    let env = Env::default();
    let (_cid, client, _admin, operator, guardian, asset) = setup_pause_env(&env);

    client.pause(&guardian);

    let dest = Address::generate(&env);
    let payout_id = BytesN::from_array(&env, &[2u8; 32]);
    let result = client.try_sweep(&operator, &asset, &dest, &100i128, &payout_id);
    assert_eq!(result, Err(Ok(VaultError::VaultPaused)));
}

#[test]
fn test_incoming_transfer_while_paused() {
    let env = Env::default();
    let (cid, client, _admin, _operator, guardian, asset) = setup_pause_env(&env);

    client.pause(&guardian);

    let external = Address::generate(&env);
    soroban_sdk::token::StellarAssetClient::new(&env, &asset).mint(&external, &1_000i128);

    let token_client = soroban_sdk::token::Client::new(&env, &asset);
    token_client.transfer(&external, &cid, &500i128);

    assert_eq!(token_client.balance(&cid), 10_000_000_500);
}

#[test]
fn test_multisig_unpause() {
    let env = Env::default();
    let (_cid, client, admin, operator, guardian, asset) = setup_pause_env(&env);

    client.pause(&guardian);
    assert!(client.get_config().paused);

    let pid = client.propose_action(&admin, &ProposalAction::Unpause);
    client.execute_proposal(&admin, &pid);
    assert!(!client.get_config().paused);

    let dest = Address::generate(&env);
    let pid_al = client.propose_action(
        &admin,
        &ProposalAction::SetAllowlist(asset.clone(), dest.clone(), true),
    );
    client.execute_proposal(&admin, &pid_al);

    let payout_id = BytesN::from_array(&env, &[3u8; 32]);
    client.payout(&operator, &asset, &dest, &100i128, &1u64, &payout_id);

    let token_client = soroban_sdk::token::Client::new(&env, &asset);
    assert_eq!(token_client.balance(&dest), 100);
}

#[test]
fn test_already_paused() {
    let env = Env::default();
    let (_cid, client, _admin, _operator, guardian, _asset) = setup_pause_env(&env);

    client.pause(&guardian);
    let result = client.try_pause(&guardian);
    assert_eq!(result, Err(Ok(VaultError::AlreadyPaused)));
}
