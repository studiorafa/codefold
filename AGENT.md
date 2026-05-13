# AGENT.md

## Mission

`codefold` is a Rust CLI that helps AI coding agents and developers inspect source files without wasting context.

It folds source text into compact, retrievable pockets:

```bash
codefold file.lua
codefold file.lua --get 1
codefold file.lua --inline 1
```

Normal folding is a deterministic, local, read-only code-context viewport. Optional AI features may add labels or routing only when explicitly requested.

The core product is not a parser, project indexer, semantic detector, or source mutator.

## Stable Product Contract

Protect stable defaults while allowing deliberate expansion.

Default behavior must stay:

- deterministic from local inputs
- read-only against source files
- language-agnostic
- non-networked
- reproducible through tests and contract docs

Optional extensions must stay:

- explicit at the CLI surface
- isolated at the edge of the architecture
- backed by focused tests
- documented in the smallest owning `docs/*_CONTRACT.md`
- reversible without changing deterministic core behavior

The core loop remains:

```text
see less → identify target → ask for more → stay grounded
```

Prefer systemic clarity over clever local code. Minimalism means fewer moving parts and clearer contracts, not refusal to improve.

## Codebase Ownership

Workspace ownership:

```text
crates/codefold-core   deterministic fold engine, model, filters, ranges, render primitives
crates/codefold-cli    args, commands, stdout/stderr, exits, CLI validation
crates/codefold-ai     optional AI, config, providers, credentials, prompts, packing
```

Dependency direction:

- `codefold-core` must not depend on Clap, terminal output, process exits, config files, network, credentials, or AI.
- `codefold-cli` may compose core and optional AI, but should stay a thin command/process boundary.
- `codefold-ai` may depend on core model data, but must not change fold planning, pocket IDs, source ranges, or raw retrieval semantics.
- Cross-crate changes must preserve owner boundaries or improve them.

## Architecture

The deterministic pipeline is:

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

Optional AI runs after deterministic folding and consumes folded or packed context. AI output may annotate or route; it must not redefine the folded model.

Keep IO/config/network at edges. Keep core functions explicit, typed, and easy to test.

No language-specific parsing.
No AST logic in core.
No import/function/class detection in core.
No hidden state.
No comments used to excuse unclear code.
No source-file mutation.

## Public CLI Surface

Current supported surface:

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

Add or change CLI surface only when:

- ownership is clear between CLI/core/AI
- behavior is covered by a focused test
- `README.md` and the owning `docs/*_CONTRACT.md` are updated
- default deterministic behavior remains unchanged unless the contract intentionally changes

## Pocket and Filtering Rules

Default output folds deeper regions:

```text
<#1 lines=50 chars=890>
```

Pocket IDs are numeric, stateless, and regenerated per request.

`--get` returns pocket contents only.
`--inline` expands pockets inside the folded view.
JSON output exposes pocket metadata structurally; agents should not scrape text markers.

Filters are generic string/regex rules, not language features.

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

Filtering must operate on the fold model, not as a final grep over rendered text.

## Autonomous Improvement

Leave touched code better than you found it when the improvement is local, evidence-backed, and low-risk.

When editing a module, autonomously improve:

- misleading names
- nearby duplication
- dead or unreachable paths
- unclear ownership boundaries
- missing focused tests for changed behavior
- contract docs that no longer match code

Do not ask permission for small cleanup directly tied to the change.
Do not start broad refactors unless repeated invariant breakage, duplicated validation, or boundary leaks prove the scope.
Do not preserve bad patterns just because they are existing patterns; replace them when the safer path is clear and contained.

## Modular Design Rules

Module names must describe ownership or domain behavior. Avoid vague names such as `utils`, `helpers`, `manager`, `misc`, or `common`.

Prefer:

- typed requests/responses at boundaries
- pure functions inside core
- small modules with one reason to change
- explicit errors over stringly-typed failure paths
- shared validation where the same invariant appears twice

Avoid:

- hidden global state
- unchecked external input
- swallowed errors
- broad traits or abstractions without repeated concrete need
- new dependencies when standard library or existing project patterns are enough

## Quality and Validation

Before considering work done:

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

Validate the smallest reliable scope first, then broaden before handoff when shared behavior changed.
Use tests to explain behavior. Keep code names and module boundaries clear enough that comments are rarely needed.

## Version + Git Closeout

Any task that changes tracked files must make an explicit SemVer decision before final validation.

Default decision:

- PATCH for compatible fixes, docs, tests, CI, refactors, performance, and tooling.
- MINOR for compatible public features, and for breaking public contract changes while `0.y.z`.
- MAJOR for breaking public contract changes after `1.0.0`.

If the user specifies patch/minor/major, obey it unless SemVer evidence requires a higher bump.
If the version changes, update root `Cargo.toml` `[workspace.package].version`, internal workspace dependency versions, `Cargo.lock`, and `CHANGELOG.md`.
Release tags must be `vX.Y.Z`.

Before commit:

```bash
cargo fmt --all -- --check
just check
just test
just check-ai
just test-ai
```

After validation, commit and push the current branch automatically when the user requested a coding task and no higher-priority harness rule blocks git.
If a version changed, create and push the `vX.Y.Z` tag after the commit.
If no remote, auth, branch, or permission blocks commit/push/tag, stop and report the exact blocker and next command.

## Work Discipline

Do not trust first impressions. Treat suspected failures as hypotheses until a command, test, fixture, or code path proves the affected variables and trigger.

Before editing, identify:

- owning crate/module
- invariant being changed or preserved
- expected test or fixture impact
- contract doc that owns the behavior

Prefer this loop:

```text
inspect contract → form hypothesis → reproduce/prove → patch smallest invariant → add regression → validate
```

Behavior changes require focused regression tests.
Contract changes require updating the smallest owning `docs/*_CONTRACT.md`.
Generated outputs must stay untracked unless intentionally versioned. Check ignore rules when build output, caches, snapshots, editor files, or install smoke directories appear in the tree.

Use web research when local knowledge may be stale or when the decision depends on official external contracts:

```text
Rust/Cargo/clap/testing release practices
current dependency behavior
publishing/package rules
security or platform behavior
documentation claims linked from README
```

Prefer official sources first: Rust Book, Cargo Book, docs.rs, crate docs, project repositories, and Rust API Guidelines. Do not browse for deterministic local code facts; inspect the repo instead.

## Documentation Rules

Documentation is agent navigation infrastructure. Keep it small, named by contract, and easy to skip.

Allowed Markdown files:

- `README.md` — public quickstart, examples, and links to contract docs.
- `AGENT.md` — maintainer rules for future coding agents.
- `CHANGELOG.md` — released and unreleased user-visible changes.
- `CONTRIBUTING.md` — contributor workflow and validation expectations.
- `SECURITY.md` — supported versions and vulnerability reporting.
- `CODE_OF_CONDUCT.md` — optional future community standard only when enforceable contact/process exists.
- `docs/*_CONTRACT.md` — durable behavior contracts for one narrow surface.

Markdown filenames must be `LOUD_SNAKE_CASE.md`, except established root convention files such as `README.md` and `AGENT.md`.
Do not create bland catch-all names such as `NOTES.md`, `IDEAS.md`, `TODO.md`, `OVERVIEW.md`, `MISC.md`, or `REFERENCE.md`.
Before creating a new doc, update an existing contract unless the new material has a distinct `read_when`.

Every `docs/*_CONTRACT.md` file must use this header:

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

Use these required sections, in order:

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
- Minimal examples that prove usage.
- Validation commands or tests tied to the contract.
- Cross-links to the smallest related contract.

Do not put in docs:

- Brainstorms, proposal history, or abandoned designs.
- Generic language/framework advice.
- Duplicated code comments or copied source listings.
- Temporary TODOs, status reports, meeting notes, or changelog fragments.
- Secrets, credentials, local machine state, or unpublished provider keys.
- Large exhaustive references when a code path or test is the source of truth.

When deleting or merging docs, update all links in `README.md` and other Markdown in the same change.

Maintain `AGENT.md` itself:

- If repo reality contradicts `AGENT.md`, update `AGENT.md` in the same change.
- If user repeats repo-specific guidance twice, encode the durable rule minimally.
- Add only enforceable repo guidance; avoid taste, temporary status, generic advice, or broad philosophy.

## Final Rule

When unsure, preserve this contract:

```text
default behavior stays local, deterministic, read-only, language-agnostic; optional extensions stay isolated, tested, documented, and reversible
```
