#![allow(dead_code)]

use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VaultError {
    // Initialization and Governance (100-199)
    EmptyAdmins = 100,
    TooManyAdmins = 101,
    DuplicateAdmin = 102,
    InvalidThreshold = 103,
    InvalidProposalTtl = 104,
    Unauthorized = 105,
    AlreadyAdmin = 106,
    NotAdmin = 107,
    ThresholdExceedsAdmins = 108,
    DuplicateInitialRole = 109,

    // Proposals (200-299)
    ProposalNotFound = 200,
    ProposalAlreadyExecuted = 201,
    ProposalExpired = 202,
    ProposalNotExpired = 203,
    AlreadyApproved = 204,
    InsufficientApprovals = 205,

    // Pause State (300-399)
    VaultPaused = 300,
    AlreadyPaused = 301,
    NotPaused = 302,

    // Policy, Outflow and Replay Protection (400-499)
    InvalidAmount = 400,
    InvalidSubAccountId = 401,
    InvalidPolicy = 402,
    PolicyNotFound = 403,
    DestinationNotAllowed = 404,
    ExceedsTxLimit = 405,
    ExceedsWindowLimit = 406,
    DuplicatePayoutId = 407,
    PayoutNotFound = 408,
    ArithmeticOverflow = 409,
}
