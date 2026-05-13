# Versioning Contract

doc:id: versioning-contract
read_when: changing crate versions, release notes, release tags, CLI help version text, GitHub release workflow, or maintainer closeout rules
owns: SemVer policy, version bump rules, release tag format, changelog requirements, and version metadata consistency
source_of_truth:
- `Cargo.toml`
- `Cargo.lock`
- `CHANGELOG.md`
- `crates/codefold-cli/src/cli.rs`
- `crates/codefold-cli/tests/cli.rs`
not_for:
- CLI flag behavior; use `CLI_CONTRACT.md`
- Release validation command inventory; use `VALIDATION_CONTRACT.md`
- Temporary proposal history or unpublished release notes

## Rules

`codefold` uses Semantic Versioning as `MAJOR.MINOR.PATCH`.
The current version source of truth is root `Cargo.toml` `[workspace.package].version`.

- PATCH: backward-compatible bug fixes, performance work, docs, tests, CI, refactors, and tooling that do not expand or break the public contract.
- MINOR: backward-compatible public features; while `0.y.z`, also use MINOR for breaking public contract changes.
- MAJOR: breaking public contract changes after `1.0.0`.

Every version bump must update:

- root `Cargo.toml` `[workspace.package].version`
- internal workspace dependency versions for `codefold-core` and `codefold-ai`
- `Cargo.lock`
- `CHANGELOG.md`

Every release tag must use `vX.Y.Z`.
Every version bump must have a matching `CHANGELOG.md` entry before commit.

## Examples

Patch bump from current `0.1.0`:

```text
0.1.0 → 0.1.1
```

Patch edit locations:

```toml
[workspace.package]
version = "0.1.1"

[workspace.dependencies]
codefold-ai = { version = "0.1.1", path = "crates/codefold-ai" }
codefold-core = { version = "0.1.1", path = "crates/codefold-core" }
```

Then regenerate `Cargo.lock`.

## Validation

```bash
cargo fmt --all -- --check
just check
just test
just check-ai
just test-ai
cargo run -p codefold -- --help
```

`crates/codefold-cli/tests/cli.rs` checks that CLI help exposes versioning text, workspace dependency versions match the root version, and `CHANGELOG.md` contains the current version heading.

## Related

- `CLI_CONTRACT.md` owns visible command behavior.
- `VALIDATION_CONTRACT.md` owns required checks before release.
- `AGENT.md` owns maintainer closeout discipline for future coding agents.
