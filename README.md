<p align="center">
  <img src="assets/icon.png" alt="CodeFold icon" width="128">
</p>

<h1 align="center">CodeFold</h1>

<p align="center">See the shape first. Open the exact pocket when it matters.</p>

---

## Overview

Deterministic source-file folding for compact AI and developer context.

`codefold` is a Rust CLI that shows the shape of a source file while hiding deeper regions in numbered, retrievable pockets. It helps AI coding agents and humans inspect code without reading every line first.

```bash
codefold file.py
codefold file.py --get 1
```

The first command prints a compact folded view. The second command prints the raw source hidden behind pocket `1`.

## Should you use it?

Use `codefold` if you need to:

- Give an AI agent less code first, then retrieve exact hidden regions on demand.
- Skim large source files while keeping indentation structure visible.
- Filter folded source by text, regex, line range, or pocket ID.
- Produce deterministic text or JSON output for tools and scripts.
- Keep normal operation local, read-only, language-agnostic, and non-networked.

Do not use `codefold` if you need:

- AST parsing, symbol search, import graphs, type analysis, or refactoring.
- Semantic summaries by default.
- Multi-file project indexing.
- Source mutation.

## Status

`codefold` is currently `0.1.0`. The CLI is usable, but public behavior should still be treated as early and contract-driven. Changes to supported behavior are documented in [`CHANGELOG.md`](CHANGELOG.md) and the files in [`docs/`](docs/).

## Install

Requirements:

- Rust toolchain compatible with [`rust-toolchain.toml`](rust-toolchain.toml).
- [`just`](https://github.com/casey/just) for repository task shortcuts, or plain `cargo`.

Build and install the local release binary:

```bash
just install
```

Or install from the CLI crate path:

```bash
cargo install --path crates/codefold-cli --locked --force
```

Optional AI commands are excluded from the default build. Install with the `ai` feature only if you want AI labels, AI question routing, provider config, and credential storage:

```bash
just install-ai
cargo install --path crates/codefold-cli --locked --force --features ai
```

## Agent skill

Install the CodeFold skill from this repository so AI coding agents know when and how to use the CLI safely.
Requires a GitHub CLI version with `gh skill` commands.

```bash
gh skill install studiorafa/codefold skills/codefold --agent codex --scope user
gh skill install studiorafa/codefold skills/codefold --agent claude-code --scope user
gh skill install studiorafa/codefold skills/codefold --agent gemini-cli --scope user
```

For a project-scoped install, use `--scope project` instead of `--scope user`.

Update installed skills with:

```bash
gh skill update codefold --dry-run
gh skill update codefold
```

Pin to a release tag when reproducibility matters:

```bash
gh skill install studiorafa/codefold skills/codefold@v0.1.0 --agent codex --scope user
```

The skill does not bundle the `codefold` binary. Install the CLI separately before asking an agent to use the skill.

## Quick start

```bash
codefold tests/fixtures/lua_basic.lua
codefold tests/fixtures/lua_basic.lua --get 1
codefold tests/fixtures/python_basic.py --depth 1 --inline 1
codefold tests/fixtures/ts_basic.ts --matches "return .*;"
codefold tests/fixtures/rust_basic.rs --line-numbers
codefold tests/fixtures/rust_basic.rs --format json
```

Folded regions render as pocket markers:

```text
<#1 lines=4 chars=120>
```

Pocket IDs are stateless. The same file content and same command options should produce the same IDs. Different depth, range, filter, or file content may produce different pockets.

## Core CLI

```bash
codefold <file>
codefold <file> --depth <n>
codefold <file> --get <ids>
codefold <file> --inline <ids>
codefold <file> --contains <text>
codefold <file> --starts <text>
codefold <file> --ends <text>
codefold <file> --matches <regex>
codefold <file> --exclude <text>
codefold <file> --exclude-starts <text>
codefold <file> --exclude-matches <regex>
codefold <file> --range <start:end>
codefold <file> --max-chars <n>
codefold <file> --line-numbers
codefold <file> --format json
```

AI-enabled builds also support:

```bash
codefold <file> --ai-label
codefold <file> --ask <question>
codefold <file> --ai-label --ask <question>
codefold --config <path> <file> --ai-label
codefold ai login
codefold ai status
codefold ai logout
codefold ai config path
codefold ai config defaults
codefold ai config show
```

`--ai-label` summarizes hidden pockets for navigation. `--ask` routes a question to relevant pocket IDs and suggests a `--get` command.

AI features may send folded or packed code context to the configured provider. Do not use them on code you cannot send to that provider.

## Documentation

- CLI behavior: [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md)
- Core folding behavior: [`docs/CORE_BEHAVIOR.md`](docs/CORE_BEHAVIOR.md)
- Optional AI, config, credentials, and AiPack: [`docs/AI_CONTRACT.md`](docs/AI_CONTRACT.md)
- JSON output: [`docs/JSON_CONTRACT.md`](docs/JSON_CONTRACT.md)
- Fixtures and validation: [`docs/VALIDATION_CONTRACT.md`](docs/VALIDATION_CONTRACT.md)
- Versioning and release rules: [`docs/VERSIONING_CONTRACT.md`](docs/VERSIONING_CONTRACT.md)

## Contributing

Before opening a pull request:

1. Read [`AGENT.md`](AGENT.md), [`CONTRIBUTING.md`](CONTRIBUTING.md), and the smallest relevant `docs/*_CONTRACT.md`.
2. Keep changes scoped to one behavior or invariant.
3. Add focused tests for behavior changes.
4. Update public docs or contract docs in the same change as the behavior they describe.
5. Make an explicit SemVer decision. Docs-only, test-only, refactors, and compatible fixes are normally PATCH.
6. Run validation:

```bash
cargo fmt --all -- --check
just check
just test
just check-ai
just test-ai
```

## Security

Normal folding is local, read-only, and non-networked. Optional AI features are opt-in and can send code context to the configured provider.

Report security issues through [`SECURITY.md`](SECURITY.md). Do not open public issues for vulnerabilities.

## License

MIT. See [`LICENSE`](LICENSE).
