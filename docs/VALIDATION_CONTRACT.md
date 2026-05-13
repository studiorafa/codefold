# Validation Contract

doc:id: validation-contract
read_when: changing release checks, fixture coverage rules, smoke commands, or acceptance criteria
owns: validation commands, fixture discipline, local release acceptance, and smoke-test expectations
source_of_truth:
- `justfile`
- `Cargo.toml`
- `crates/*/tests`
- `skills/*/SKILL.md`
- `tests/fixtures`
not_for:
- Behavior specs already owned by `CORE_BEHAVIOR.md`, `CLI_CONTRACT.md`, `JSON_CONTRACT.md`, or `AI_CONTRACT.md`
- Publishing plans, changelog notes, or release announcements
- Generic Rust quality guidance

## Rules

Before a 0.1.0 change is accepted:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets --features codefold/ai -- -D warnings`
- `cargo test --workspace --features codefold/ai`
- `cargo install --path crates/codefold-cli --locked --force --root target/install-smoke`
- `cargo install --path crates/codefold-cli --locked --force --features ai --root target/install-smoke-ai`
- `cargo run -p codefold -- --help`
- skill frontmatter validation for `skills/*/SKILL.md`

Prefer the smallest reliable validation while working, then run broader checks before handoff when the change touches shared behavior.

Fixture rules:

- Fixtures live in `tests/fixtures`.
- Each fixture demonstrates one behavior class.
- Fixtures must avoid language-specific parser expectations.
- New edge cases need a focused regression test, not only a fixture file.

Publishing is intentionally disabled for 0.1.0 local validation.
A crates.io release needs a real repository URL and a registry plan that publishes `codefold-core` before `codefold`.

## Examples

Manual smoke:

```bash
cargo run -p codefold -- tests/fixtures/lua_basic.lua
cargo run -p codefold -- tests/fixtures/lua_basic.lua --get 1
cargo run -p codefold -- tests/fixtures/lua_basic.lua --contains "return message"
cargo run -p codefold -- tests/fixtures/lua_basic.lua --format json
cargo run -p codefold -- --help
```

Skill install docs smoke:

```bash
gh skill install --help
gh skill update --help
```

Run these only when `gh` with `skill` commands is available locally.

Fixture inventory:

```text
tests/fixtures/empty_file.txt
tests/fixtures/lua_basic.lua
tests/fixtures/python_basic.py
tests/fixtures/rust_basic.rs
tests/fixtures/ts_basic.ts
tests/fixtures/weird_indent.txt
```

## Validation

```bash
just fmt
just check
just test
just check-ai
just test-ai
```

Use `just run -- <args>` for quick local CLI probes and `just run-ai -- <args>` for AI-enabled probes.

For skills, verify each `skills/*/SKILL.md` has YAML frontmatter with `name` and `description`.

## Related

- `CORE_BEHAVIOR.md` owns fixture meaning.
- `CLI_CONTRACT.md` owns smoke command semantics.
- `JSON_CONTRACT.md` owns JSON smoke expectations.
- `VERSIONING_CONTRACT.md` owns version consistency and changelog expectations.
