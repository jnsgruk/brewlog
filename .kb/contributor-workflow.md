# Preface

Use this guide for development commands and repository-wide contribution requirements.

IMPORTANT: Read the `.kb/agents.md` file.


# Laws

## §1 - Verification

Before finishing a task, run `workshop run -- pre-commit` or run `prek run -av` from a Workshop shell. Review whether the change needs additional test coverage.

## §2 - User-facing changes

Update [README.md](../README.md) if a change adds, removes, or renames CLI commands, environment variables, or user-facing features. Update [scripts/bootstrap-db.sh](../scripts/bootstrap-db.sh) if a change affects CLI commands, flags, or entity fields used by the bootstrap script.

## §3 - Commits

Provide a draft Conventional Commit message. Commit only when requested. Use `--no-gpg-sign` when committing autonomously and omit `Co-Authored-By` trailers.


# Concepts

## Development commands

Run these from a Workshop shell. See [Development Setup](../README.md#development-setup) for the host commands and browser test setup.

```bash
prek run -av
cargo build
cargo test
cargo clippy --allow-dirty --fix
sqlx migrate add <name>
```

Use `workshop run -- fmt` to format Rust, shell, and assets. SQLx creates migrations in `migrations/`.

## Test organization

CLI tests live in `tests/cli/` and server tests live in `tests/server/`. Mock external APIs with `wiremock`. See the existing uses of `define_crud_tests!`, `define_datastar_entity_tests!`, `define_cli_auth_test!`, and `define_cli_list_test!` before adding coverage.
