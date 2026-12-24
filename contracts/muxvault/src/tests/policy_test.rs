use soroban_sdk::{testutils::Address as _, vec, Address, Env};

use crate::errors::VaultError;
use crate::types::{OperatorPolicy, ProposalAction};
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

fn setup_with_operator(env: &Env) -> (MuxVaultContractClient<'_>, Address, Address, Address) {
    env.mock_all_auths();

    let admin1 = Address::generate(env);
    let admin2 = Address::generate(env);
    let operator = Address::generate(env);
    let asset = Address::generate(env);
    let admins = vec![env, admin1.clone(), admin2.clone()];

    let contract_id = env.register(
        MuxVaultContract,
        (
            admins,
            1u32,
            3600u64,
            vec![env, operator.clone()],
            vec![env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(env, &contract_id);
    (client, admin1, operator, asset)
}

fn set_policy_via_proposal(
    client: &MuxVaultContractClient<'_>,
    admin: &Address,
    operator: &Address,
    asset: &Address,
    policy: OperatorPolicy,
) {
    let pid = client.propose_action(
        admin,
        &ProposalAction::SetPolicy(operator.clone(), asset.clone(), policy),
    );
    client.execute_proposal(admin, &pid);
}

#[test]
fn test_invalid_policy_zero_per_tx() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);
    let result = client.try_propose_action(
        &admin,
        &ProposalAction::SetPolicy(
            operator,
            asset,
            OperatorPolicy {
                per_tx_limit: 0,
                window_limit: 1000,
                window_secs: 3600,
                require_allowlist: false,
            },
        ),
    );
    assert_eq!(result, Err(Ok(VaultError::InvalidPolicy)));
}

#[test]
fn test_invalid_policy_window_lt_per_tx() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);
    let result = client.try_propose_action(
        &admin,
        &ProposalAction::SetPolicy(
            operator,
            asset,
            OperatorPolicy {
                per_tx_limit: 1000,
                window_limit: 500,
                window_secs: 3600,
                require_allowlist: false,
            },
        ),
    );
    assert_eq!(result, Err(Ok(VaultError::InvalidPolicy)));
}

#[test]
fn test_invalid_policy_zero_window_secs() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);
    let result = client.try_propose_action(
        &admin,
        &ProposalAction::SetPolicy(
            operator,
            asset,
            OperatorPolicy {
                per_tx_limit: 1000,
                window_limit: 5000,
                window_secs: 0,
                require_allowlist: false,
            },
        ),
    );
    assert_eq!(result, Err(Ok(VaultError::InvalidPolicy)));
}

#[test]
fn test_set_and_get_policy() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);

    set_policy_via_proposal(
        &client,
        &admin,
        &operator,
        &asset,
        OperatorPolicy {
            per_tx_limit: 1000,
            window_limit: 5000,
            window_secs: 3600,
            require_allowlist: false,
        },
    );

    let policy = client.get_policy(&operator, &asset);
    assert!(policy.is_some());
    let p = policy.unwrap();
    assert_eq!(p.per_tx_limit, 1000);
    assert_eq!(p.window_limit, 5000);
    assert_eq!(p.window_secs, 3600);
    assert!(!p.require_allowlist);
}

#[test]
fn test_remove_policy() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);

    set_policy_via_proposal(
        &client,
        &admin,
        &operator,
        &asset,
        OperatorPolicy {
            per_tx_limit: 1000,
            window_limit: 5000,
            window_secs: 3600,
            require_allowlist: false,
        },
    );
    assert!(client.get_policy(&operator, &asset).is_some());

    let pid = client.propose_action(
        &admin,
        &ProposalAction::RemovePolicy(operator.clone(), asset.clone()),
    );
    client.execute_proposal(&admin, &pid);
    assert!(client.get_policy(&operator, &asset).is_none());
}

#[test]
fn test_set_allowlist_toggle() {
    let env = Env::default();
    let (client, admin, _operator, asset) = setup_with_operator(&env);
    let dest = Address::generate(&env);

    assert!(!client.is_allowlisted(&asset, &dest));

    let pid = client.propose_action(
        &admin,
        &ProposalAction::SetAllowlist(asset.clone(), dest.clone(), true),
    );
    client.execute_proposal(&admin, &pid);
    assert!(client.is_allowlisted(&asset, &dest));

    let pid2 = client.propose_action(
        &admin,
        &ProposalAction::SetAllowlist(asset.clone(), dest.clone(), false),
    );
    client.execute_proposal(&admin, &pid2);
    assert!(!client.is_allowlisted(&asset, &dest));
}

#[test]
fn test_spend_window_initially_none() {
    let env = Env::default();
    let (client, admin, operator, asset) = setup_with_operator(&env);

    set_policy_via_proposal(
        &client,
        &admin,
        &operator,
        &asset,
        OperatorPolicy {
            per_tx_limit: 3000,
            window_limit: 5000,
            window_secs: 3600,
            require_allowlist: false,
        },
    );

    let sw = client.get_spend_window(&operator, &asset);
    assert!(sw.is_none());
}

#[test]
fn test_per_tx_limit_boundary() {
    let env = Env::default();
    let (client, admin, operator, _asset) = setup_with_operator(&env);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let asset = sac.address();
    let sac_client = soroban_sdk::token::StellarAssetClient::new(&env, &asset);

    let contract_addr = client.address.clone();
    sac_client.mint(&contract_addr, &10_000i128);

    let pid_role = client.propose_action(
        &admin,
        &ProposalAction::SetPolicy(
            operator.clone(),
            asset.clone(),
            OperatorPolicy {
                per_tx_limit: 1000,
                window_limit: 5000,
                window_secs: 3600,
                require_allowlist: false,
            },
        ),
    );
    client.execute_proposal(&admin, &pid_role);

    let dest = Address::generate(&env);
    let pid1 = soroban_sdk::BytesN::from_array(&env, &[1u8; 32]);
    client.payout(&operator, &asset, &dest, &1000i128, &1u64, &pid1);

    let pid2 = soroban_sdk::BytesN::from_array(&env, &[2u8; 32]);
    let result = client.try_payout(&operator, &asset, &dest, &1001i128, &1u64, &pid2);
    assert_eq!(result, Err(Ok(VaultError::ExceedsTxLimit)));
}
