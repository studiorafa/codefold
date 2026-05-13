# AGENT.md

## Product Contract

`codefold` = Rust CLI for agents/devs to inspect source with less ctx. It folds source into compact, retrievable pockets:

```bash
codefold file.lua
codefold file.lua --get 1
codefold file.lua --inline 1
```

Core invariant = deterministic from local inputs + source read-only + language-agnostic + non-networked + reproducible by tests/contract docs.
Normal folding = local read-only code viewport. Optional AI labels/routes only on explicit request.
Core ≠ parser, project indexer, semantic detector, source mutator.
Core loop = `see less → identify target → ask for more → stay grounded`.
Minimalism = fewer parts + clearer contracts, not refusal to improve.

Default behavior must preserve core invariant.
Optional extensions must be explicit at CLI, isolated at edges, focused-tested, documented in smallest owner `docs/*_CONTRACT.md`, reversible without deterministic core change.

## Boundaries

Ownership:

```text
crates/codefold-core   deterministic fold engine, model, filters, ranges, render primitives
crates/codefold-cli    args, commands, stdout/stderr, exits, CLI validation
crates/codefold-ai     optional AI, config, providers, credentials, prompts, packing
```

Deps:

- `codefold-core` must not depend on Clap, terminal output, exits, config files, network, credentials, AI.
- `codefold-cli` may compose core + optional AI, but stays thin command/process boundary.
- `codefold-ai` may depend on core model data, but must not change fold planning, pocket IDs, source ranges, raw retrieval semantics.
- Cross-crate changes must preserve/improve owner boundaries.

Pipeline:

```text
CLI args
→ FoldRequest
→ SourceFile
→ indentation analysis
→ range selection
→ fold planning
→ filtering
→ pocket expansion
→ rendering
→ output
```

Optional AI runs after deterministic folding and consumes folded/packed ctx. AI may annotate/route; must not redefine folded model.
Keep IO/config/network at edges. Keep core fns explicit, typed, testable.

No language-specific parsing.
No AST logic in core.
No import/function/class detection in core.
No hidden state.
No comments excusing unclear code.
No source-file mutation.

## Public CLI Surface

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

Add/change CLI only when:

- ownership is clear across CLI/core/AI
- behavior has focused tests
- `README.md` + owner `docs/*_CONTRACT.md` are updated
- core invariant stays unless contract intentionally changes

## Pocket + Filter Rules

Default output folds deeper regions:

```text
<#1 lines=50 chars=890>
```

Pocket IDs = numeric + stateless + regenerated/request.
`--get` returns pocket contents only.
`--inline` expands pockets in folded view.
JSON exposes pocket metadata structurally; agents should not scrape markers.
Filters = generic string/regex, not language features.
Filtering must operate on fold model, not final grep over rendered text.

Good:

```bash
codefold app.py --starts "def "
codefold main.rs --contains "fn "
codefold file.lua --exclude-starts "--"
```

Avoid:

```bash
codefold file --symbols
codefold file --imports
codefold file --no-comments
```

## Change Discipline

Before editing, identify owner crate/module, invariant changed/preserved, expected test/fixture impact, owner contract doc.

Loop:

```text
inspect contract → form hypothesis → reproduce/prove → patch smallest invariant → add regression → validate
```

Do not trust first impressions. Suspected failures are hypotheses until command/test/fixture/code path proves variables + trigger.
Leave touched code better when improvement is local, evidenced, low-risk.
Behavior changes require focused regression tests.
Contract changes require updating smallest owner `docs/*_CONTRACT.md`.
Generated outputs stay untracked unless intentionally versioned; check ignore rules for build output, caches, snapshots, editor files, install smoke dirs.

Autonomously improve:

- misleading names
- nearby duplication
- dead/unreachable paths
- unclear ownership boundaries
- missing focused tests for changed behavior
- contract docs stale vs code

Prefer:

- systemic clarity over clever local code
- typed req/res at boundaries
- pure fns inside core
- small modules with one reason to change
- explicit errors over stringly failure paths
- shared validation when same invariant appears twice

Avoid:

- broad refactors unless repeated invariant breaks, duplicated validation, or boundary leaks prove scope
- permission asks for small cleanup tied to change
- preserving existing bad patterns when safer path is clear + contained
- vague module names: `utils`, `helpers`, `manager`, `misc`, `common`
- hidden global state
- unchecked external input
- swallowed errors
- broad traits/abstractions without repeated concrete need
- new deps when stdlib/existing patterns suffice

Use web research when local knowledge may be stale or official external contracts decide:

```text
Rust/Cargo/clap/testing release practices
current dependency behavior
publishing/package rules
security or platform behavior
documentation claims linked from README
```

Prefer official sources: Rust Book, Cargo Book, docs.rs, crate docs, project repos, Rust API Guidelines. Do not browse deterministic local code facts; inspect repo.

## Validation + Closeout

Before done:

```bash
just check
just test
```

Expected `just` commands:

```bash
just fmt
just fix
just test
just check
just run -- <args>
just install
just snapshot
```

Validate smallest reliable scope first; broaden before handoff when shared behavior changed.
Use tests to explain behavior. Keep names/boundaries clear enough that comments are rarely needed.

Any tracked-file change needs explicit SemVer decision before final validation.
Default SemVer:

- PATCH for compatible fixes, docs, tests, CI, refactors, performance, tooling.
- MINOR for compatible public features, and breaking public contract changes while `0.y.z`.
- MAJOR for breaking public contract changes after `1.0.0`.

If user specifies patch/minor/major, obey unless SemVer evidence requires higher bump.
If version changes, update root `Cargo.toml` `[workspace.package].version`, internal workspace dep versions, `Cargo.lock`, `CHANGELOG.md`.
Release tags must be `vX.Y.Z`.

Before commit:

```bash
cargo fmt --all -- --check
just check
just test
just check-ai
just test-ai
```

After validation, commit + push current branch automatically when user requested coding task and no higher-priority harness rule blocks git.
If version changed, create + push `vX.Y.Z` tag after commit.
If remote/auth/branch/permission blocks commit/push/tag, stop and report exact blocker + next command.

## Documentation Rules

Docs = agent nav infra. Keep small, contract-named, skippable.

Allowed Markdown:

- `README.md` — public quickstart, examples, links to contract docs.
- `AGENT.md` — maintainer rules for future coding agents.
- `CHANGELOG.md` — released/unreleased user-visible changes.
- `CONTRIBUTING.md` — contributor workflow + validation expectations.
- `SECURITY.md` — supported versions + vulnerability reporting.
- `CODE_OF_CONDUCT.md` — optional future community standard only when enforceable contact/process exists.
- `docs/*_CONTRACT.md` — durable behavior contracts for one narrow surface.
- `skills/*/SKILL.md` — portable agent skill entrypoint.
- `skills/*/references/*.md` — skill-only references loaded on demand.

Markdown filenames must be `LOUD_SNAKE_CASE.md`, except root conventions like `README.md` and `AGENT.md`.
Do not create catch-all names: `NOTES.md`, `IDEAS.md`, `TODO.md`, `OVERVIEW.md`, `MISC.md`, `REFERENCE.md`.
Before creating new doc, update existing contract unless new material has distinct `read_when`.
When deleting/merging docs, update all links in `README.md` and other Markdown in same change.

Every `docs/*_CONTRACT.md` must use this header:

```markdown
# <Surface> Contract

doc:id: <stable-kebab-id>
read_when: <one sentence saying exactly when an agent should open this file>
owns: <specific behavior/API/files this doc owns>
source_of_truth:
- <code path, test path, or command>
not_for:
- <what must not be stored here>
```

Required sections, in order:

```markdown
## Rules
## Examples
## Validation
## Related
```

Put in docs:

- Durable user-visible behavior.
- CLI/API/JSON/config contracts.
- Invariants future edits must preserve.
- Minimal examples proving usage.
- Validation commands/tests tied to contract.
- Cross-links to smallest related contract.

Do not put in docs:

- Brainstorms, proposal history, abandoned designs.
- Generic language/framework advice.
- Duplicated code comments or copied source listings.
- Temporary TODOs, status reports, meeting notes, changelog fragments.
- Secrets, credentials, local machine state, unpublished provider keys.
- Large exhaustive refs when code path/test is source of truth.

Maintain `AGENT.md` itself:

- If repo reality contradicts `AGENT.md`, update `AGENT.md` in same change.
- If user repeats repo-specific guidance twice, encode durable rule minimally.
- Add only enforceable repo guidance; avoid taste, temporary status, generic advice, broad philosophy.

## Final Rule

When unsure, preserve:

```text
default behavior stays local, deterministic, read-only, language-agnostic; optional extensions stay isolated, tested, documented, and reversible
```
