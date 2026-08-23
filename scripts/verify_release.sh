#!/usr/bin/env bash
# ==============================================================================
# bgustcrawler Release Verification Gate
# Runs cargo check/test and ensures no internal files (models, scripts, mcp,
# worker) leak into the cargo distribution package. Run BEFORE `git push`
# and `cargo publish`.
# ==============================================================================

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)"
echo "==> bgustcrawler release verification v${VERSION}"
echo

FAIL=0

echo "==> [1/4] cargo check (workspace)"
if ! cargo check --workspace --quiet; then FAIL=1; echo "    FAILED"; else echo "    OK"; fi

echo "==> [2/4] cargo test (workspace)"
if ! cargo test --workspace --quiet; then FAIL=1; echo "    FAILED"; else echo "    OK"; fi

echo "==> [3/4] cargo package (forbidden internal files scan)"
TMP_DIR="$(mktemp -d)"
if ! cargo package --allow-dirty --no-verify --list > "$TMP_DIR/cargo-list.txt" 2>/dev/null; then
  FAIL=1; echo "    FAILED (cargo package)"
else
  node -e '
    const fs = require("fs");
    const files = fs.readFileSync(process.argv[1], "utf8").split("\n").filter(Boolean);
    const forbidden = files.filter(f => !f.includes(".cargo_vcs_info.json") &&
      /(^|\/)(models|docs|scripts|mcp|worker)(\/|$)/.test(f) ||
      /NOTICE|LICENSES\/|Dockerfile|\.gitignore|SHA256SUMS/.test(f));
    if (forbidden.length) {
      console.error("FORBIDDEN IN CARGO PACKAGE:");
      forbidden.forEach(f => console.error("  - " + f));
      process.exit(1);
    }
    console.log("    cargo package clean (" + files.length + " files)");
  ' "$TMP_DIR/cargo-list.txt" || { FAIL=1; echo "    FAILED"; }
fi

echo "==> [4/4] MCP server smoke (initialize + tools/list)"
if ! printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | cargo run -q -p bgustcrawler-mcp 2>/dev/null | grep -q '"tools"'; then
  FAIL=1; echo "    FAILED"; else echo "    OK"; fi

rm -rf "$TMP_DIR"

echo
if [ "$FAIL" -ne 0 ]; then
  echo "==> RELEASE VERIFICATION FAILED — do NOT publish."
  exit 1
fi
echo "==> RELEASE VERIFICATION OK — ready to git push and cargo publish."