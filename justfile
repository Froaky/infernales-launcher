# Infernales developer commands. Run `just` to list them.
# Works on Windows (PowerShell) and Unix shells.
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# PowerShell refuses to run npm.ps1 where script execution is off, so Windows calls npm.cmd.
npm := if os() == "windows" { "npm.cmd" } else { "npm" }

default:
    @just --list

# Open the app in development mode (needs `cargo install tauri-cli --version "^2"`).
dev:
    cd app/src-tauri; cargo tauri dev

# Run every test: Rust workspace and the repository scripts.
test:
    cargo test --workspace
    node --test "scripts/**/*.test.mjs"

# The "done" criterion of AGENTS.md section 13: everything must pass.
check: check-format check-lint test check-ui check-layers check-i18n check-release-metadata check-deny check-unused size

# Format the Rust code.
fmt:
    cargo fmt --all

# Measure installer, executable and UI against the budgets of docs/RENDIMIENTO.md.
size:
    node scripts/size-report.mjs

# Regenerate the TypeScript types from Rust (ts-rs exports them when the tests run).
gen-types:
    cargo test --workspace export_bindings

check-format:
    cargo fmt --all -- --check

check-lint:
    cargo clippy --workspace --all-targets -- -D warnings

# The interface: a clean install from the lockfile, the type check and the unit tests. Rust
# and the repository scripts are covered by `test`; the interface build is covered by `size`.
check-ui:
    {{npm}} --prefix app/ui ci
    {{npm}} --prefix app/ui run check
    {{npm}} --prefix app/ui test

check-layers:
    node scripts/check-layers.mjs

check-i18n:
    node scripts/check-i18n.mjs

# Release name and version must agree everywhere; pass a tag (`just check-release-metadata v0.1.0`) to compare it too.
check-release-metadata tag="":
    node scripts/check-release-metadata.mjs {{tag}}

# Reject signatures of automated tools in a commit message file (AGENTS.md section 11).
check-commit-message file:
    node scripts/check-commit-message.mjs {{file}}

check-deny:
    cargo deny check

check-unused:
    cargo machete

# Documents the one-time installation of the tools used by `just check`.
# It prints the commands and installs NOTHING by itself: run them yourself.
setup:
    @echo "Install these tools once (each one is a global install):"
    @echo "  cargo install just --locked"
    @echo "  cargo install cargo-deny --locked"
    @echo "  cargo install cargo-machete --locked"
    @echo "  cargo install cargo-bloat --locked"
    @echo "  lefthook: https://lefthook.dev/installation/  (for example: winget install evilmartians.lefthook)"
    @echo "Then enable the Git hooks with: lefthook install"
