# AI Contract

doc:id: ai-contract
read_when: changing `--ai-label`, `--ask`, AI config, provider credentials, model prompts, AiPack, or AI warnings
owns: optional AI behavior, provider setup, config precedence, credential handling, AiPack compression, and AI failure behavior
source_of_truth:
- `crates/codefold-ai/src`
- `crates/codefold-cli/src/command.rs`
- `crates/codefold-cli/tests/cli.rs`
not_for:
- Normal deterministic folding; use `CORE_BEHAVIOR.md`
- Full JSON field contract; use `JSON_CONTRACT.md`
- Release acceptance checklist; use `VALIDATION_CONTRACT.md`

## Rules

`codefold` is local, deterministic, read-only, and language-agnostic by default.
Source builds are lean by default. AI provider, credential-store, runtime, and network dependencies are included only when building `codefold` with the `ai` feature, for example:

```bash
cargo run -p codefold --features ai -- src/payment.rs --ai-label
just install-ai
```

Without the `ai` feature, AI flags and subcommands fail with guidance to rebuild with `--features ai` or run `just install-ai`.

AI runs only when explicitly requested:

```bash
codefold src/payment.rs --ai-label
codefold src/payment.rs --ask "where are retries handled?"
codefold src/payment.rs --ai-label --ask "where are retries handled?"
```

Normal commands do not use AI, network, API keys, or provider config.

`--ai-label` sends packed hidden pocket contents to the configured AI provider and asks for concise navigation labels.
Labels do not replace exact source. Pocket IDs, ranges, raw source retrieval, and fold behavior stay deterministic.

`--ask` routes a question to relevant pocket IDs.
When used without `--ai-label`, routing uses only the folded view and pocket metadata. It must not claim hidden code was inspected.
When used with `--ai-label`, routing can use labels generated from hidden pocket content.

Config precedence:

```text
CLI --config > CODEFOLD_CONFIG > platform user config > built-in defaults
environment variables override file/default values
```

Default config path:

- Windows: `%APPDATA%\codefold\config.toml`
- macOS: `~/Library/Application Support/codefold/config.toml`
- Linux: `$XDG_CONFIG_HOME/codefold/config.toml` or `~/.config/codefold/config.toml`

`codefold` does not auto-read repo-local config files. Use `--config` or `CODEFOLD_CONFIG` when project-specific config is intentional.

Credential lookup for Gemini:

1. `GEMINI_API_KEY`
2. OS credential store
3. missing-key setup error

`codefold ai login` prompts for the API key with hidden input. It must not accept an `--api-key` flag.
`codefold ai status` never prints full or partial keys.
Credential identity is `service: codefold`, `account: gemini`.

AiPack is internal compression used only for `--ai-label`.
It reduces cheap-model input while preserving exact retrieval through normal `codefold --get`.
AiPack never changes source files, pocket IDs, pocket ranges, normal folded output, raw `--get` output, or deterministic core behavior.

AiPack pipeline per pocket:

1. Preserve the first anchor line exactly.
2. Preserve original line order.
3. Collapse repeated blank lines.
4. Build a local dictionary from repeated expensive text.
5. Alias repeated quoted strings.
6. Alias repeated long identifiers.
7. Alias repeated dotted or namespaced paths.
8. Alias repeated long exact lines.
9. Enforce per-pocket and total input budgets.

AiPack aliases only repeated candidates that save enough estimated characters after dictionary overhead.
It does not alias short keywords such as `let`, `const`, `fn`, `return`, or `if`.

Privacy rule: `--ask` and `--ai-label` send folded or packed code context to the configured AI provider.
Do not use AI features on code that cannot be sent to that provider.

Failure rule: if folding succeeds but the provider fails or returns malformed JSON, text output shows a warning and the deterministic folded view. JSON output remains valid and includes warnings under `ai.warnings`.

## Examples

AI label output:

```text
<#2 lines=260 chars=9820>
<ai: Coordinates charge creation, timeout retries, provider fallback, and final error mapping.>
```

AI route output:

```text
AI route:
  inspect: 2,3
  confidence: high
  reason: Pocket #2 handles retry flow; pocket #3 handles provider timeout details.

Suggested next command:
  codefold src/payment.rs --get 2,3
```

Config example:

```toml
[ai]
provider = "gemini"
model = "gemini-2.5-flash-lite"

[ai.pack.budget]
max_chars_per_pocket = 8000
max_total_chars = 32000
max_pockets = 12

[ai.pack.alias]
identifier_min_occurrences = 3
string_min_occurrences = 2
path_min_occurrences = 2
line_min_occurrences = 2
min_estimated_saving_chars = 20

[ai.pack.candidates]
max_candidates = 24
alias_length_estimate = 3
long_identifier_min_chars = 20
string_literal_min_chars = 8
path_min_segments = 3
repeated_line_min_chars = 40

[ai.output]
max_summary_chars = 360
max_reason_chars = 600
```

Environment variables:

```bash
CODEFOLD_AI_PROVIDER=gemini
CODEFOLD_AI_MODEL=gemini-2.5-flash-lite
CODEFOLD_CONFIG=/path/to/config.toml
CODEFOLD_AI_PACK_MAX_CHARS_PER_POCKET=8000
CODEFOLD_AI_PACK_MAX_TOTAL_CHARS=32000
CODEFOLD_AI_PACK_MAX_POCKETS=12
CODEFOLD_AI_ALIAS_IDENTIFIER_MIN_OCCURRENCES=3
CODEFOLD_AI_ALIAS_STRING_MIN_OCCURRENCES=2
CODEFOLD_AI_ALIAS_PATH_MIN_OCCURRENCES=2
CODEFOLD_AI_ALIAS_LINE_MIN_OCCURRENCES=2
CODEFOLD_AI_ALIAS_MIN_SAVING_CHARS=20
CODEFOLD_AI_PACK_MAX_CANDIDATES=24
CODEFOLD_AI_ALIAS_LENGTH_ESTIMATE=3
CODEFOLD_AI_LONG_IDENTIFIER_MIN_CHARS=20
CODEFOLD_AI_STRING_LITERAL_MIN_CHARS=8
CODEFOLD_AI_PATH_MIN_SEGMENTS=3
CODEFOLD_AI_REPEATED_LINE_MIN_CHARS=40
CODEFOLD_AI_MAX_SUMMARY_CHARS=360
CODEFOLD_AI_MAX_REASON_CHARS=600
```

Credential variables such as `GEMINI_API_KEY` are separate from config. Do not put API keys in config files.

## Validation

```bash
cargo test -p codefold-ai --features provider-genai,native-keyring
cargo test -p codefold-cli --features ai --test cli
```

Invalid AI config must error before any network call.
Normal non-AI commands must not parse AI config and must be unaffected by broken AI env/config.

## Related

- `CLI_CONTRACT.md` owns command inventory and CLI dispatch.
- `JSON_CONTRACT.md` owns serialized `ai` output fields.
- `CORE_BEHAVIOR.md` owns deterministic fold behavior AI must not change.
