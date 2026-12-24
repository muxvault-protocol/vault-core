#!/usr/bin/env bash
set -euo pipefail

# MuxVault Testnet Bootstrap Script
# Uses Stellar Testnet + Friendbot only. Zero real funds.

NETWORK="testnet"
NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
RPC_URL="https://soroban-testnet.stellar.org"
HORIZON_URL="https://horizon-testnet.stellar.org"

echo "=== MuxVault Testnet Bootstrap ==="
echo ""

# Generate deployer keypair
echo "Generating deployer account..."
DEPLOYER_SECRET=$(stellar keys generate deployer-muxvault --network "$NETWORK" 2>&1 | tail -1 || true)
DEPLOYER_ADDR=$(stellar keys address deployer-muxvault 2>/dev/null)
echo "Deployer: $DEPLOYER_ADDR"

# Fund via Friendbot
echo "Funding deployer via Friendbot..."
curl -s "https://friendbot.stellar.org/?addr=$DEPLOYER_ADDR" > /dev/null
echo "Funded."

# Generate tUSDC issuer
echo "Generating tUSDC issuer..."
stellar keys generate tusdc-issuer --network "$NETWORK" 2>/dev/null || true
ISSUER_ADDR=$(stellar keys address tusdc-issuer 2>/dev/null)
echo "tUSDC Issuer: $ISSUER_ADDR"

curl -s "https://friendbot.stellar.org/?addr=$ISSUER_ADDR" > /dev/null
echo "Issuer funded."

# Wrap tUSDC as SAC
echo "Wrapping tUSDC as Stellar Asset Contract..."
C_TUSDC=$(stellar contract asset deploy \
    --asset "tUSDC:$ISSUER_ADDR" \
    --source-account tusdc-issuer \
    --network "$NETWORK" 2>&1 | tail -1)
echo "tUSDC SAC: $C_TUSDC"

# Build the contract
echo ""
echo "Building muxvault.wasm..."
stellar contract build
WASM_PATH="target/wasm32v1-none/release/muxvault.wasm"
WASM_SIZE=$(stat --printf="%s" "$WASM_PATH" 2>/dev/null || stat -f "%z" "$WASM_PATH" 2>/dev/null)
echo "Wasm size: $WASM_SIZE bytes"

# Deploy the contract
echo ""
echo "Deploying MuxVault contract..."
C_VAULT=$(stellar contract deploy \
    --wasm "$WASM_PATH" \
    --source-account deployer-muxvault \
    --network "$NETWORK" \
    -- \
    --admins "[\"$DEPLOYER_ADDR\"]" \
    --threshold 1 \
    --proposal_ttl_secs 3600 \
    --initial_operators "[]" \
    --initial_guardians "[]" 2>&1 | tail -1)
echo "MuxVault Contract: $C_VAULT"

DEPLOYED_LEDGER=$(curl -s "$HORIZON_URL/accounts/$DEPLOYER_ADDR" | grep -oP '"sequence":\s*"\K[0-9]+' || echo "unknown")

echo ""
echo "=== Deployment Complete ==="
echo ""
echo "Export these variables to interact with the contract:"
echo ""
echo "  export C_VAULT=\"$C_VAULT\""
echo "  export C_TUSDC=\"$C_TUSDC\""
echo "  export DEPLOYED_LEDGER=\"$DEPLOYED_LEDGER\""
echo ""
echo "All operations used Stellar Testnet. No real funds were spent."
