#![allow(dead_code)]

use soroban_sdk::{vec, Address, Env};

use crate::access;
use crate::errors::VaultError;
use crate::events;
use crate::pausable;
use crate::policy;
use crate::storage;
use crate::types::{Proposal, ProposalAction, VaultConfig};

pub fn validate_action(
    _env: &Env,
    config: &VaultConfig,
    action: &ProposalAction,
) -> Result<(), VaultError> {
    match action {
        ProposalAction::AddAdmin(addr) => {
            if access::is_admin(config, addr) {
                return Err(VaultError::AlreadyAdmin);
            }
            if config.admins.len() >= storage::MAX_ADMINS {
                return Err(VaultError::TooManyAdmins);
            }
        }
        ProposalAction::RemoveAdmin(addr) => {
            if !access::is_admin(config, addr) {
                return Err(VaultError::NotAdmin);
            }
            if config.admins.len() <= 1 {
                return Err(VaultError::EmptyAdmins);
            }
            if config.admins.len() <= config.threshold {
                return Err(VaultError::ThresholdExceedsAdmins);
            }
        }
        ProposalAction::SetThreshold(t) => {
            if *t == 0 {
                return Err(VaultError::InvalidThreshold);
            }
            if *t > config.admins.len() {
                return Err(VaultError::ThresholdExceedsAdmins);
            }
        }
        ProposalAction::SetPolicy(_, _, p) => {
            policy::validate_policy(p)?;
        }
        ProposalAction::Unpause => {
            if !config.paused {
                return Err(VaultError::NotPaused);
            }
        }
        ProposalAction::GrantRole(_, _)
        | ProposalAction::RevokeRole(_, _)
        | ProposalAction::RemovePolicy(_, _)
        | ProposalAction::SetAllowlist(_, _, _) => {}
    }
    Ok(())
}

pub fn propose_action(
    env: &Env,
    proposer: &Address,
    action: ProposalAction,
) -> Result<u64, VaultError> {
    proposer.require_auth();
    let mut config = storage::get_config(env);
    access::require_admin(&config, proposer)?;
    validate_action(env, &config, &action)?;

    let proposal_id = config.next_proposal_id;
    config.next_proposal_id = proposal_id
        .checked_add(1)
        .ok_or(VaultError::ArithmeticOverflow)?;
    storage::set_config(env, &config);

    let now = env.ledger().timestamp();
    let expires_at = now
        .checked_add(config.proposal_ttl_secs)
        .ok_or(VaultError::ArithmeticOverflow)?;

    let proposal = Proposal {
        id: proposal_id,
        proposer: proposer.clone(),
        action,
        approvals: vec![env, proposer.clone()],
        created_at: now,
        expires_at,
        executed: false,
    };

    storage::set_proposal(env, &proposal);
    storage::extend_instance_ttl(env);

    events::ProposalCreated {
        proposal_id,
        proposer: proposer.clone(),
        expires_at,
    }
    .publish(env);

    Ok(proposal_id)
}

pub fn approve_proposal(
    env: &Env,
    approver: &Address,
    proposal_id: u64,
) -> Result<u32, VaultError> {
    approver.require_auth();
    let config = storage::get_config(env);
    access::require_admin(&config, approver)?;

    let mut proposal = storage::get_proposal(env, proposal_id)?;

    if proposal.executed {
        return Err(VaultError::ProposalAlreadyExecuted);
    }
    if env.ledger().timestamp() > proposal.expires_at {
        return Err(VaultError::ProposalExpired);
    }

    for i in 0..proposal.approvals.len() {
        if proposal.approvals.get(i) == Some(approver.clone()) {
            return Err(VaultError::AlreadyApproved);
        }
    }

    proposal.approvals.push_back(approver.clone());
    storage::set_proposal(env, &proposal);
    storage::extend_instance_ttl(env);

    let active_count = access::count_active_approvals(&config, &proposal.approvals);

    events::ProposalApproved {
        proposal_id,
        approver: approver.clone(),
        approval_count: active_count,
    }
    .publish(env);

    Ok(active_count)
}

pub fn execute_proposal(env: &Env, executor: &Address, proposal_id: u64) -> Result<(), VaultError> {
    executor.require_auth();
    let mut config = storage::get_config(env);
    access::require_admin(&config, executor)?;

    let mut proposal = storage::get_proposal(env, proposal_id)?;

    if proposal.executed {
        return Err(VaultError::ProposalAlreadyExecuted);
    }
    let now = env.ledger().timestamp();
    if now > proposal.expires_at {
        return Err(VaultError::ProposalExpired);
    }

    let active_approvals = access::count_active_approvals(&config, &proposal.approvals);
    if active_approvals < config.threshold {
        return Err(VaultError::InsufficientApprovals);
    }

    validate_action(env, &config, &proposal.action)?;

    proposal.executed = true;
    storage::set_proposal(env, &proposal);

    apply_action(env, &mut config, &proposal.action, proposal_id, now)?;

    storage::set_config(env, &config);
    storage::extend_instance_ttl(env);

    events::ProposalExecuted {
        proposal_id,
        executor: executor.clone(),
        executed_at: now,
    }
    .publish(env);

    Ok(())
}

fn apply_action(
    env: &Env,
    config: &mut VaultConfig,
    action: &ProposalAction,
    proposal_id: u64,
    now: u64,
) -> Result<(), VaultError> {
    match action {
        ProposalAction::AddAdmin(addr) => {
            config.admins.push_back(addr.clone());
            events::AdminUpdated {
                admin: addr.clone(),
                added: true,
            }
            .publish(env);
        }
        ProposalAction::RemoveAdmin(addr) => {
            let mut new_admins = soroban_sdk::Vec::new(env);
            for i in 0..config.admins.len() {
                let a = config.admins.get(i).expect("admin index");
                if a != *addr {
                    new_admins.push_back(a);
                }
            }
            config.admins = new_admins;
            events::AdminUpdated {
                admin: addr.clone(),
                added: false,
            }
            .publish(env);
        }
        ProposalAction::SetThreshold(t) => {
            config.threshold = *t;
            events::ThresholdUpdated { new_threshold: *t }.publish(env);
        }
        ProposalAction::GrantRole(account, role) => {
            storage::set_role(env, account, role.clone());
            events::RoleUpdated {
                account: account.clone(),
                role: role.clone(),
                granted: true,
            }
            .publish(env);
        }
        ProposalAction::RevokeRole(account, role) => {
            storage::remove_role(env, account, role.clone());
            events::RoleUpdated {
                account: account.clone(),
                role: role.clone(),
                granted: false,
            }
            .publish(env);
        }
        ProposalAction::SetPolicy(operator, asset, p) => {
            storage::set_policy(env, operator, asset, p);
            events::PolicyUpdated {
                operator: operator.clone(),
                asset: asset.clone(),
                active: true,
                per_tx_limit: p.per_tx_limit,
                window_limit: p.window_limit,
                window_secs: p.window_secs,
                require_allowlist: p.require_allowlist,
            }
            .publish(env);
        }
        ProposalAction::RemovePolicy(operator, asset) => {
            storage::remove_policy(env, operator, asset);
            events::PolicyUpdated {
                operator: operator.clone(),
                asset: asset.clone(),
                active: false,
                per_tx_limit: 0,
                window_limit: 0,
                window_secs: 0,
                require_allowlist: false,
            }
            .publish(env);
        }
        ProposalAction::SetAllowlist(asset, destination, allowed) => {
            storage::set_allowlist(env, asset, destination, *allowed);
            events::AllowlistUpdated {
                asset: asset.clone(),
                destination: destination.clone(),
                allowed: *allowed,
            }
            .publish(env);
        }
        ProposalAction::Unpause => {
            pausable::set_paused(env, config, false)?;
            events::VaultUnpaused {
                proposal_id,
                unpaused_at: now,
            }
            .publish(env);
        }
    }
    Ok(())
}

pub fn prune_proposal(env: &Env, proposal_id: u64) -> Result<(), VaultError> {
    let proposal = storage::get_proposal(env, proposal_id)?;

    if !proposal.executed && env.ledger().timestamp() <= proposal.expires_at {
        return Err(VaultError::ProposalNotExpired);
    }

    storage::remove_proposal(env, proposal_id);
    storage::extend_instance_ttl(env);

    events::ProposalPruned {
        proposal_id,
        pruned_at: env.ledger().timestamp(),
    }
    .publish(env);

    Ok(())
}
