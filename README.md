# codefold

`codefold` is a deterministic, language-agnostic source-file folding CLI for AI coding agents and developers.

AI agents waste tokens when they read entire source files just to understand shape. `codefold` solves that by keeping shallow structure visible and folding deeper regions into retrievable pockets.

Core loop:

```bash
codefold file.py
codefold file.py --get 1
```

The first command shows the compact folded view. The second retrieves the raw content hidden behind pocket `1`.

## What codefold does

- Reads one UTF-8 source file.
- Computes indentation depth.
- Folds deeper contiguous regions into pockets.
- Lets callers retrieve pockets by deterministic ID.
- Supports generic string and regex filters.
- Emits text or JSON.

## What codefold does not do

`codefold` is not a parser and not a summarizer.

It does not understand language semantics. It does not inspect ASTs, imports, symbols, types, functions, classes, or comments. It uses text, indentation, line ranges, filters, and output limits.

## Pocket markers

Folded regions render as compact pocket markers, for example:

```text
<#1 lines=4 chars=120>
```

Pocket IDs are stateless. Same file content and same command options should produce the same IDs. Different depth, range, filter, or file content may produce different pockets.

## Examples

### Lua

```bash
codefold tests/fixtures/lua_basic.lua
codefold tests/fixtures/lua_basic.lua --get 1
codefold tests/fixtures/lua_basic.lua --contains "return"
```

### Python

```bash
codefold tests/fixtures/python_basic.py
codefold tests/fixtures/python_basic.py --depth 1
codefold tests/fixtures/python_basic.py --inline 1
```

### TypeScript

```bash
codefold tests/fixtures/ts_basic.ts --starts "export"
codefold tests/fixtures/ts_basic.ts --matches "return .*;"
```

### Rust

```bash
codefold tests/fixtures/rust_basic.rs
codefold tests/fixtures/rust_basic.rs --line-numbers
codefold tests/fixtures/rust_basic.rs --format json
```

## CLI surface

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

## Optional AI

AI is opt-in at runtime and compile time. Source builds are lean by default; build or install with the `ai` feature to enable provider, credential-store, and AiPack commands:

```bash
just install-ai
cargo run -p codefold --features ai -- src/payment.rs --ai-label
```

Normal commands do not use network, API keys, provider config, or heavy AI dependencies.

```bash
codefold ai login
codefold src/payment.rs --ai-label
codefold src/payment.rs --ai-label --ask "where are retries handled?"
codefold src/payment.rs --get 2
```

`--ai-label` summarizes hidden pockets for navigation. `--ask` routes a question to relevant pocket IDs and suggests a `--get` command.
AI features send folded or packed code context to the configured provider. Do not use them on code you cannot send to that provider.

Persistent keys are stored through the OS credential store. This reduces plaintext and accidental leakage, but it does not protect against malware or a compromised user account.
AI budgets and compression constraints are configurable with `codefold ai config defaults`, a config file, or environment variables.

## Documentation

Open the smallest contract that owns the behavior you are changing:

- CLI surface: [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md)
- Core folding behavior: [`docs/CORE_BEHAVIOR.md`](docs/CORE_BEHAVIOR.md)
- Optional AI, config, credentials, and AiPack: [`docs/AI_CONTRACT.md`](docs/AI_CONTRACT.md)
- JSON shape: [`docs/JSON_CONTRACT.md`](docs/JSON_CONTRACT.md)
- Fixtures and validation: [`docs/VALIDATION_CONTRACT.md`](docs/VALIDATION_CONTRACT.md)
- Versioning and release rules: [`docs/VERSIONING_CONTRACT.md`](docs/VERSIONING_CONTRACT.md)
- Contributor workflow: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Security reporting: [`SECURITY.md`](SECURITY.md)

## Development

```bash
just check
just test
just check-ai
just test-ai
just fmt
just run -- tests/fixtures/lua_basic.lua
just install
just install-ai
```
