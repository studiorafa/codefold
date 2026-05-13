---
name: codefold
description: Use when inspecting large source files, reducing context, folding code, retrieving exact hidden pockets, or giving AI agents compact source views. Do not use as a parser, symbol indexer, AST tool, refactoring engine, or import/type analyzer.
---

# CodeFold

Use `codefold` to inspect one source file through a compact folded viewport, then retrieve exact hidden regions by pocket ID.

## Safety

- First check availability with `codefold --version`.
- If missing, tell the user CodeFold CLI is required and ask before installing it.
- Default commands are local, deterministic, read-only, language-agnostic, and non-networked.
- Ask before using `--ai-label` or `--ask`; AI features may send folded or packed code context to the configured provider.
- Never claim CodeFold understands symbols, types, imports, functions, classes, or ASTs. It folds by text, indentation, line ranges, filters, and output limits.

## Default workflow

1. Run `codefold <file>` to see visible structure plus pocket markers like `<#1 lines=50 chars=890>`.
2. Use the visible structure to pick pocket IDs.
3. Run `codefold <file> --get <ids>` to retrieve exact raw hidden content.
4. Use `--inline <ids>` when the user needs selected pockets expanded inside the folded view.
5. Use `--format json` when an agent needs structured pocket metadata instead of text markers.

## When to use filters

- Use `--contains`, `--starts`, `--ends`, or `--matches` to keep relevant visible lines or pockets with matching hidden lines.
- Use `--exclude`, `--exclude-starts`, or `--exclude-matches` to remove irrelevant visible lines or pockets with matching hidden lines.
- Use `--range <start:end>` for a specific 1-based inclusive line range.
- Use `--line-numbers` when line references matter.

## When not to use CodeFold

- Do not use for semantic symbol lookup, import graphs, type analysis, project indexing, or refactoring.
- Do not mutate source files as part of CodeFold use.
- If the task needs semantic understanding, use CodeFold only as a navigation aid, then verify with language-aware tools/tests.

## Reference

For command recipes, read `references/cli.md`.
