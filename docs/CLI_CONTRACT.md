# CLI Contract

doc:id: cli-contract
read_when: changing flags, subcommands, argument parsing, help text, or CLI-visible errors
owns: `codefold` command surface, CLI argument semantics, and opt-in AI command entrypoints
source_of_truth:
- `crates/codefold-cli/src/cli.rs`
- `crates/codefold-cli/src/command.rs`
- `crates/codefold-cli/tests/cli.rs`
not_for:
- JSON response fields; use `JSON_CONTRACT.md`
- Folding internals; use `CORE_BEHAVIOR.md`
- AI provider/config internals; use `AI_CONTRACT.md`

## Rules

`codefold` reads one UTF-8 file and renders either a folded viewport or selected pocket contents.

Supported surface:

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

- `--depth` controls visible indentation depth; deeper contiguous lines become pockets.
- `--get` accepts IDs and ranges like `1,3-5`, then prints pocket contents only.
- `--inline` expands selected pockets inside the folded view.
- Include filters keep matching visible lines or pockets with matching hidden lines.
- Exclude filters remove matching visible lines or pockets with matching hidden lines.
- `--range` is inclusive and 1-based.
- `--max-chars` truncates rendered text and appends a truncation marker.
- `--format json` changes output shape only; it must not change fold semantics.
- `--help` shows the package version and a concise SemVer policy summary.
- `--ai-label` and `--ask` are opt-in AI features. Source builds are lean by default; without the `ai` feature these commands fail with rebuild guidance.
- `codefold ai login/status/logout` manage persistent API keys through the OS credential store.
- `--config` loads an explicit AI config file for AI features and AI management commands.
- Errors print to stderr and exit non-zero.

Normal folded output never requires network, API keys, or provider config.

## Examples

```bash
codefold tests/fixtures/lua_basic.lua
codefold tests/fixtures/lua_basic.lua --get 1
codefold tests/fixtures/python_basic.py --depth 1 --inline 1
codefold tests/fixtures/ts_basic.ts --matches "return .*;"
codefold tests/fixtures/rust_basic.rs --line-numbers
```

## Validation

```bash
cargo test -p codefold-cli --test cli
cargo test -p codefold-cli --features ai --test cli
just test
```

Smoke CLI changes with:

```bash
cargo run -p codefold -- tests/fixtures/lua_basic.lua
cargo run -p codefold -- tests/fixtures/lua_basic.lua --get 1
cargo run -p codefold -- tests/fixtures/lua_basic.lua --contains "return message"
cargo run -p codefold --features ai -- tests/fixtures/lua_basic.lua --ai-label
cargo run -p codefold -- --help
```

## Related

- `CORE_BEHAVIOR.md` owns folding, pockets, filters, ranges, and edge cases.
- `JSON_CONTRACT.md` owns `--format json` fields.
- `AI_CONTRACT.md` owns AI feature behavior after CLI dispatch.
- `VERSIONING_CONTRACT.md` owns version text policy exposed in help.
