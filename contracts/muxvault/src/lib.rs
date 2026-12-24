#![no_std]

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Vec};

mod access;
mod errors;
mod events;
mod pausable;
mod policy;
mod proposals;
mod storage;
mod types;
mod vault;

use errors::VaultError;
use types::{
    OperatorPolicy, PayoutRecord, Proposal, ProposalAction, Role, SpendWindow, VaultConfig,
};

#[contract]
pub struct MuxVaultContract;

#[contractimpl]
impl MuxVaultContract {
    pub fn __constructor(
        env: Env,
        admins: Vec<Address>,
        threshold: u32,
        proposal_ttl_secs: u64,
        initial_operators: Vec<Address>,
        initial_guardians: Vec<Address>,
    ) -> Result<(), VaultError> {
        if admins.is_empty() {
            return Err(VaultError::EmptyAdmins);
        }
        if admins.len() > storage::MAX_ADMINS {
            return Err(VaultError::TooManyAdmins);
        }
        if access::has_duplicate(&admins) {
            return Err(VaultError::DuplicateAdmin);
        }
        if threshold < 1 || threshold > admins.len() {
            return Err(VaultError::InvalidThreshold);
        }
        if !(storage::MIN_PROPOSAL_TTL_SECS..=storage::MAX_PROPOSAL_TTL_SECS)
            .contains(&proposal_ttl_secs)
        {
            return Err(VaultError::InvalidProposalTtl);
        }
        if access::has_duplicate(&initial_operators) {
            return Err(VaultError::DuplicateInitialRole);
        }
        if access::has_duplicate(&initial_guardians) {
            return Err(VaultError::DuplicateInitialRole);
        }

        let config = VaultConfig {
            admins,
            threshold,
            paused: false,
            proposal_ttl_secs,
            next_proposal_id: 1,
            executed_payout_count: 0,
        };
        storage::set_config(&env, &config);

        for i in 0..initial_operators.len() {
            let addr = initial_operators.get(i).expect("operator index");
            storage::set_role(&env, &addr, Role::Operator);
        }
        for i in 0..initial_guardians.len() {
            let addr = initial_guardians.get(i).expect("guardian index");
            storage::set_role(&env, &addr, Role::Guardian);
        }

        storage::extend_instance_ttl(&env);

        events::VaultInitialized {
            admin_count: config.admins.len(),
            threshold: config.threshold,
            proposal_ttl_secs: config.proposal_ttl_secs,
        }
        .publish(&env);

        Ok(())
    }

    pub fn payout(
        env: Env,
        operator: Address,
        asset: Address,
        to: Address,
        amount: i128,
        sub_account_id: u64,
        payout_id: BytesN<32>,
    ) -> Result<(), VaultError> {
        vault::payout(
            &env,
            &operator,
            &asset,
            &to,
            amount,
            sub_account_id,
            &payout_id,
        )
    }

    pub fn sweep(
        env: Env,
        operator: Address,
        asset: Address,
        to: Address,
        amount: i128,
        payout_id: BytesN<32>,
    ) -> Result<(), VaultError> {
        vault::sweep(&env, &operator, &asset, &to, amount, &payout_id)
    }

    pub fn pause(env: Env, caller: Address) -> Result<(), VaultError> {
        caller.require_auth();
        let mut config = storage::get_config(&env);
        access::require_role_or_admin(&env, &config, &caller, Role::Guardian)?;
        pausable::set_paused(&env, &mut config, true)?;
        storage::extend_instance_ttl(&env);

        events::VaultPaused {
            caller,
            paused_at: env.ledger().timestamp(),
        }
        .publish(&env);

        Ok(())
    }

    pub fn propose_action(
        env: Env,
        proposer: Address,
        action: ProposalAction,
    ) -> Result<u64, VaultError> {
        proposals::propose_action(&env, &proposer, action)
    }

    pub fn approve_proposal(
        env: Env,
        approver: Address,
        proposal_id: u64,
    ) -> Result<u32, VaultError> {
        proposals::approve_proposal(&env, &approver, proposal_id)
    }

    pub fn execute_proposal(
        env: Env,
        executor: Address,
        proposal_id: u64,
    ) -> Result<(), VaultError> {
        proposals::execute_proposal(&env, &executor, proposal_id)
    }

    pub fn prune_proposal(env: Env, proposal_id: u64) -> Result<(), VaultError> {
        proposals::prune_proposal(&env, proposal_id)
    }

    pub fn bump_instance_ttl(env: Env) {
        storage::extend_instance_ttl(&env);
    }

    pub fn bump_payout_ttl(env: Env, payout_id: BytesN<32>) -> Result<(), VaultError> {
        storage::bump_payout_ttl(&env, &payout_id)
    }

    pub fn get_config(env: Env) -> VaultConfig {
        storage::get_config(&env)
    }

    pub fn has_role(env: Env, account: Address, role: Role) -> bool {
        storage::has_role(&env, &account, role)
    }

    pub fn get_policy(env: Env, operator: Address, asset: Address) -> Option<OperatorPolicy> {
        storage::get_policy(&env, &operator, &asset)
    }

    pub fn get_spend_window(env: Env, operator: Address, asset: Address) -> Option<SpendWindow> {
        storage::get_spend_window(&env, &operator, &asset)
    }

    pub fn is_allowlisted(env: Env, asset: Address, destination: Address) -> bool {
        storage::is_allowlisted(&env, &asset, &destination)
    }

    pub fn get_proposal(env: Env, proposal_id: u64) -> Option<Proposal> {
        storage::get_proposal(&env, proposal_id).ok()
    }

    pub fn get_executed_payout(env: Env, payout_id: BytesN<32>) -> Option<PayoutRecord> {
        storage::get_executed_payout(&env, &payout_id)
    }
}

#[cfg(test)]
mod tests;
