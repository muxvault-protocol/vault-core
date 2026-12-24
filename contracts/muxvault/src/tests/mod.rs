mod init_test;
mod pause_test;
mod payout_sweep_test;
mod policy_test;
mod proposals_test;
mod ttl_test;

use soroban_sdk::{testutils::Address as _, vec, Address, Env, Vec};

use crate::types::OperatorPolicy;
use crate::MuxVaultContract;
use crate::MuxVaultContractClient;

pub fn setup_env() -> Env {
    let env = Env::default();
    env.mock_all_auths();
    env
}

pub fn deploy_default(env: &Env) -> (Address, MuxVaultContractClient<'_>, Vec<Address>) {
    let admins = vec![
        env,
        Address::generate(env),
        Address::generate(env),
        Address::generate(env),
    ];
    let operators = vec![env, Address::generate(env)];
    let guardians = vec![env, Address::generate(env)];

    let contract_id = env.register(
        MuxVaultContract,
        (
            admins.clone(),
            2u32,
            3600u64,
            operators.clone(),
            guardians.clone(),
        ),
    );
    let client = MuxVaultContractClient::new(env, &contract_id);

    (contract_id, client, admins)
}

#[allow(dead_code)]
pub fn make_policy() -> OperatorPolicy {
    OperatorPolicy {
        per_tx_limit: 1_000_000_000,
        window_limit: 5_000_000_000,
        window_secs: 3600,
        require_allowlist: false,
    }
}
