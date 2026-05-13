# JSON Contract

doc:id: json-contract
read_when: changing `--format json`, serialized response fields, pocket metadata, warning fields, or AI JSON output
owns: JSON response shape, stability rules, and machine-readable output contracts
source_of_truth:
- `crates/codefold-core/src/model/response.rs`
- `crates/codefold-core/src/model/pocket.rs`
- `crates/codefold-cli/src/output.rs`
- `crates/codefold-cli/tests/cli.rs`
not_for:
- Text rendering examples except minimal JSON comparison.
- CLI flag inventory; use `CLI_CONTRACT.md`
- AI behavior beyond serialized fields; use `AI_CONTRACT.md`

## Rules

`--format json` emits a structured `FoldResponse`.

- Pocket IDs are regenerated per request from the visible folded model.
- `pockets` contains metadata only; hidden pocket text is intentionally omitted.
- Consumers should read pocket metadata from JSON, not scrape text markers.
- `warnings` is reserved for non-fatal deterministic diagnostics.
- With AI enabled, JSON includes an `ai` object.
- API keys are never serialized.
- `ai.warnings` contains non-fatal AI diagnostics, including malformed model output or budget skips.
- `ai.key_source` identifies `environment`, `keychain`, `mock`, or `none`; it never includes key material.

## Examples

Deterministic JSON:

```json
{
  "file": "tests/fixtures/lua_basic.lua",
  "depth": 0,
  "range": null,
  "line_numbers": false,
  "pockets": [
    {
      "id": 1,
      "line_start": 4,
      "line_end": 8,
      "hidden_line_start": 4,
      "hidden_line_end": 8,
      "lines": 5,
      "chars": 117,
      "indent_depth": 1
    }
  ],
  "text": "local M = {}\\n...",
  "warnings": []
}
```

AI JSON:

```json
{
  "file": "tests/fixtures/lua_basic.lua",
  "depth": 0,
  "range": null,
  "line_numbers": false,
  "pockets": [],
  "text": "...",
  "warnings": [],
  "ai": {
    "mode": "label-and-ask",
    "provider": "gemini",
    "model": "gemini-2.5-flash-lite",
    "key_source": "keychain",
    "question": "where are retries handled?",
    "labels": [
      {
        "id": 2,
        "summary": "Coordinates retry handling and provider fallback."
      }
    ],
    "route": {
      "relevant_pockets": [2],
      "confidence": "high",
      "reason": "Pocket #2 is labeled as retry handling.",
      "suggested_commands": [
        "codefold tests/fixtures/lua_basic.lua --get 2"
      ]
    },
    "warnings": []
  }
}
```

## Validation

```bash
cargo test -p codefold-cli --test cli
cargo run -p codefold -- tests/fixtures/lua_basic.lua --format json
```

When changing JSON, add assertions that parse fields structurally rather than matching marker text.

## Related

- `CLI_CONTRACT.md` owns the `--format json` flag.
- `CORE_BEHAVIOR.md` owns pocket generation.
- `AI_CONTRACT.md` owns AI behavior serialized under `ai`.
