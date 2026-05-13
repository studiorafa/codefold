# Core Behavior Contract

doc:id: core-behavior-contract
read_when: changing folding, pocket planning, filters, ranges, line handling, or fixtures for deterministic behavior
owns: language-agnostic source folding, pocket IDs, filter behavior, range behavior, text rendering invariants, and edge cases
source_of_truth:
- `crates/codefold-core/src`
- `crates/codefold-cli/tests/cli.rs`
- `tests/fixtures`
not_for:
- CLI flag inventory; use `CLI_CONTRACT.md`
- JSON schema; use `JSON_CONTRACT.md`
- AI labels, routing, packing, or credentials; use `AI_CONTRACT.md`

## Rules

`codefold` is a deterministic code-context viewport. It is not a parser, summarizer, indexer, or semantic analyzer.

- Folding is language-agnostic and indentation-driven.
- Pocket IDs are numeric, stateless, and regenerated per request.
- `--get` returns pocket contents only.
- `--inline` expands selected pockets inside the folded view.
- Filtering operates on the fold model, not as a final grep over rendered text.
- Include filters keep matching visible lines or folded pockets whose hidden lines match.
- Exclude filters remove matching visible lines or folded pockets whose hidden lines match.
- Empty files produce empty output and no pockets.
- CRLF and CR line endings normalize to LF.
- Tabs count as 4-column tab stops for indentation analysis.
- Blank lines inherit the previous nonblank indentation depth.
- Invalid UTF-8 returns a typed error.
- Invalid regex filters return a typed error before rendering.
- Unknown pocket IDs return a typed error after filtering and reindexing.
- Out-of-bounds ranges return a typed error before folding.

Fixtures live in `tests/fixtures` and cover language-agnostic indentation cases:

- `empty_file.txt` — empty input.
- `lua_basic.lua` — nested block-style indentation.
- `python_basic.py` — nested Python-style indentation.
- `rust_basic.rs` — braces plus indentation without parsing.
- `ts_basic.ts` — TypeScript-style syntax without parsing.
- `weird_indent.txt` — mixed tabs and spaces.

New fixtures should demonstrate one behavior each and avoid language-specific parser expectations.

## Examples

Default fold:

```bash
codefold tests/fixtures/lua_basic.lua
```

Shows top-level lines and folds deeper regions into markers like:

```text
<#1 lines=5 chars=117>
```

Retrieve pocket:

```bash
codefold tests/fixtures/lua_basic.lua --get 1
```

Prints only hidden text for pocket `1`.

Filter hidden folded content:

```bash
codefold tests/fixtures/lua_basic.lua --contains "return message"
```

Keeps the owning folded segment because a hidden pocket line matches.

## Validation

```bash
cargo test -p codefold-core
cargo test -p codefold-cli --test cli
```

For new behavior, add or update one focused fixture plus one regression test that proves the exact invariant.

## Related

- `CLI_CONTRACT.md` owns user-facing flag semantics.
- `JSON_CONTRACT.md` owns serialized pocket metadata.
- `VALIDATION_CONTRACT.md` owns release/check commands.
