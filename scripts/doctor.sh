#!/usr/bin/env bash
set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
NC='\033[0m'

pass() { printf "${GREEN}[OK]${NC} %s\n" "$1"; }
fail() { printf "${RED}[FAIL]${NC} %s\n" "$1"; printf "  Remedy: %s\n" "$2"; FAILED=1; }

FAILED=0

# Check Rust version >= 1.91.0
if command -v rustc &>/dev/null; then
    RUST_VER=$(rustc --version | awk '{print $2}')
    MAJOR=$(echo "$RUST_VER" | cut -d. -f1)
    MINOR=$(echo "$RUST_VER" | cut -d. -f2)
    if [ "$MAJOR" -ge 1 ] && [ "$MINOR" -ge 91 ]; then
        pass "rustc $RUST_VER"
    else
        fail "rustc $RUST_VER is too old (need >= 1.91.0)" \
            "rustup toolchain install 1.91.1 && rustup default 1.91.1"
    fi
else
    fail "rustc not found" \
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi

# Check wasm32v1-none target
if rustup target list --installed 2>/dev/null | grep -q wasm32v1-none; then
    pass "wasm32v1-none target installed"
else
    fail "wasm32v1-none target not installed" \
        "rustup target add wasm32v1-none"
fi

# Check stellar-cli >= 30.1.0
if command -v stellar &>/dev/null; then
    STELLAR_VER=$(stellar --version 2>&1 | grep -oP 'stellar \K[0-9]+\.[0-9]+\.[0-9]+' || echo "0.0.0")
    STELLAR_MAJOR=$(echo "$STELLAR_VER" | cut -d. -f1)
    STELLAR_MINOR=$(echo "$STELLAR_VER" | cut -d. -f2)
    if [ "$STELLAR_MAJOR" -ge 30 ] && [ "$STELLAR_MINOR" -ge 1 ]; then
        pass "stellar-cli $STELLAR_VER"
    else
        fail "stellar-cli $STELLAR_VER is too old (need >= 30.1.0)" \
            "cargo install stellar-cli --version 30.1.0 --locked"
    fi
else
    fail "stellar-cli not found" \
        "cargo install stellar-cli --version 30.1.0 --locked"
fi

# Check cargo-fmt and clippy
if rustup component list --installed 2>/dev/null | grep -q rustfmt; then
    pass "rustfmt installed"
else
    fail "rustfmt not installed" "rustup component add rustfmt"
fi

if rustup component list --installed 2>/dev/null | grep -q clippy; then
    pass "clippy installed"
else
    fail "clippy not installed" "rustup component add clippy"
fi

echo ""
if [ "$FAILED" -eq 0 ]; then
    printf "${GREEN}All checks passed.${NC}\n"
else
    printf "${RED}Some checks failed. See remedies above.${NC}\n"
    exit 1
fi
