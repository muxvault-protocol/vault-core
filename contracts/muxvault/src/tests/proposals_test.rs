use soroban_sdk::{
    testutils::{Address as _, Ledger},
    vec, Address, Env, Vec,
};

use crate::errors::VaultError;
use crate::types::{ProposalAction, Role};
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

fn setup_governance(env: &Env) -> (MuxVaultContractClient<'_>, Vec<Address>) {
    env.mock_all_auths();

    let admin1 = Address::generate(env);
    let admin2 = Address::generate(env);
    let admin3 = Address::generate(env);
    let admins = vec![env, admin1.clone(), admin2.clone(), admin3.clone()];

    let contract_id = env.register(
        MuxVaultContract,
        (
            admins.clone(),
            2u32,
            3600u64,
            vec![env] as soroban_sdk::Vec<Address>,
            vec![env] as soroban_sdk::Vec<Address>,
        ),
    );
    let client = MuxVaultContractClient::new(env, &contract_id);

    (client, admins)
}

#[test]
fn test_proposal_lifecycle_2_of_3() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );
    assert_eq!(pid, 1);

    let count = client.approve_proposal(&admins.get(1).unwrap(), &pid);
    assert_eq!(count, 2);

    client.execute_proposal(&admins.get(0).unwrap(), &pid);

    let config = client.get_config();
    assert_eq!(config.admins.len(), 4);
}

#[test]
fn test_insufficient_approvals() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );

    let result = client.try_execute_proposal(&admins.get(0).unwrap(), &pid);
    assert_eq!(result, Err(Ok(VaultError::InsufficientApprovals)));
}

#[test]
fn test_duplicate_approval() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );

    let result = client.try_approve_proposal(&admins.get(0).unwrap(), &pid);
    assert_eq!(result, Err(Ok(VaultError::AlreadyApproved)));
}

#[test]
fn test_expired_proposal() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );

    env.ledger().with_mut(|li| {
        li.timestamp += 7200;
    });

    let result = client.try_approve_proposal(&admins.get(1).unwrap(), &pid);
    assert_eq!(result, Err(Ok(VaultError::ProposalExpired)));
}

#[test]
fn test_removed_admin_stale_approval() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let admin1 = admins.get(0).unwrap();
    let admin2 = admins.get(1).unwrap();
    let admin3 = admins.get(2).unwrap();

    let remove_pid = client.propose_action(&admin1, &ProposalAction::RemoveAdmin(admin3.clone()));
    client.approve_proposal(&admin2, &remove_pid);
    client.execute_proposal(&admin1, &remove_pid);

    let config = client.get_config();
    assert_eq!(config.admins.len(), 2);

    let new_admin = Address::generate(&env);
    let add_pid = client.propose_action(&admin1, &ProposalAction::AddAdmin(new_admin.clone()));
    client.approve_proposal(&admin2, &add_pid);
    client.execute_proposal(&admin1, &add_pid);

    let config = client.get_config();
    assert_eq!(config.admins.len(), 3);
}

#[test]
fn test_prune_executed_proposal() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );
    client.approve_proposal(&admins.get(1).unwrap(), &pid);
    client.execute_proposal(&admins.get(0).unwrap(), &pid);

    client.prune_proposal(&pid);
    assert!(client.get_proposal(&pid).is_none());
}

#[test]
fn test_prune_expired_proposal() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );

    env.ledger().with_mut(|li| {
        li.timestamp += 7200;
    });

    client.prune_proposal(&pid);
    assert!(client.get_proposal(&pid).is_none());
}

#[test]
fn test_prune_active_proposal_rejected() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_admin = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::AddAdmin(new_admin.clone()),
    );

    let result = client.try_prune_proposal(&pid);
    assert_eq!(result, Err(Ok(VaultError::ProposalNotExpired)));
}

#[test]
fn test_set_threshold_proposal() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);

    let pid = client.propose_action(&admins.get(0).unwrap(), &ProposalAction::SetThreshold(3));
    client.approve_proposal(&admins.get(1).unwrap(), &pid);
    client.execute_proposal(&admins.get(0).unwrap(), &pid);

    let config = client.get_config();
    assert_eq!(config.threshold, 3);
}

#[test]
fn test_grant_revoke_role_proposal() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);
    let new_op = Address::generate(&env);

    let pid = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::GrantRole(new_op.clone(), Role::Operator),
    );
    client.approve_proposal(&admins.get(1).unwrap(), &pid);
    client.execute_proposal(&admins.get(0).unwrap(), &pid);
    assert!(client.has_role(&new_op, &Role::Operator));

    let pid2 = client.propose_action(
        &admins.get(0).unwrap(),
        &ProposalAction::RevokeRole(new_op.clone(), Role::Operator),
    );
    client.approve_proposal(&admins.get(1).unwrap(), &pid2);
    client.execute_proposal(&admins.get(0).unwrap(), &pid2);
    assert!(!client.has_role(&new_op, &Role::Operator));
}

#[test]
fn test_non_admin_propose_rejected() {
    let env = Env::default();
    let (client, _admins) = setup_governance(&env);
    let outsider = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let result = client.try_propose_action(&outsider, &ProposalAction::AddAdmin(new_admin));
    assert_eq!(result, Err(Ok(VaultError::Unauthorized)));
}

#[test]
fn test_revalidation_on_execution() {
    let env = Env::default();
    let (client, admins) = setup_governance(&env);

    let pid = client.propose_action(&admins.get(0).unwrap(), &ProposalAction::SetThreshold(1));
    client.approve_proposal(&admins.get(1).unwrap(), &pid);
    client.execute_proposal(&admins.get(0).unwrap(), &pid);

    let config = client.get_config();
    assert_eq!(config.threshold, 1);

    let pid2 = client.propose_action(&admins.get(0).unwrap(), &ProposalAction::SetThreshold(1));
    let result = client.try_execute_proposal(&admins.get(0).unwrap(), &pid2);
    assert!(result.is_ok());
}
