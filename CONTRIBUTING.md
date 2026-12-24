# Contributing to MuxVault Vault Core

## Local Toolchain Setup

1. Install Rust 1.91.1 with the required target and components:

```bash
rustup toolchain install 1.91.1
rustup target add wasm32v1-none --toolchain 1.91.1
rustup component add rustfmt clippy --toolchain 1.91.1
```

2. Install stellar-cli 30.1.0:

```bash
cargo install stellar-cli --version 30.1.0 --locked
```

3. Verify your setup:

```bash
./scripts/doctor.sh
```

## Verification Commands

Run all three before every commit:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Build the Wasm artifact:

```bash
stellar contract build
```

## Branch and PR Workflow

1. Fork the repository and create a feature branch from `main`.
2. Make your changes in focused, single-purpose commits.
3. Use conventional commit format: `type(scope): description`.
   - Examples: `feat(vault): add batch payout support`, `fix(policy): correct window reset edge case`, `test(pause): add double-pause rejection test`.
4. Run all verification commands before pushing.
5. Open a pull request against `main` with a clear description of the change.

## Commit Conventions

- One commit per logical unit (one module, one test file, one documentation change).
- Never bundle unrelated changes in a single commit.
- Stage files explicitly by path. Do not use `git add .` or `git add -A`.

## Code Standards

- No `unwrap()` or `expect()` outside `#[cfg(test)]` code.
- No floating-point types. All amounts are `i128` stroops; all timestamps are `u64`.
- Use `checked_add` / `checked_sub` for all arithmetic. Map overflow to `VaultError::ArithmeticOverflow`.
- Follow Checks-Effects-Interactions ordering in all state-mutating functions.
- Every privileged entrypoint calls `require_auth()` before reading or mutating state.
