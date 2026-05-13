# Contributing

Thanks for improving `codefold`.

## Workflow

1. Read `AGENT.md` and the smallest relevant `docs/*_CONTRACT.md`.
2. Decide the SemVer impact before final validation:
   - PATCH for compatible fixes, docs, tests, CI, refactors, and tooling.
   - MINOR for compatible features, and for breaking changes while `0.y.z`.
   - MAJOR for breaking changes after `1.0.0`.
3. If the version changes, update root `Cargo.toml`, internal workspace dependency versions, `Cargo.lock`, and `CHANGELOG.md`.
4. Run:

```bash
cargo fmt --all -- --check
just check
just test
just check-ai
just test-ai
```

5. Commit and push the branch. If a version changed, create and push tag `vX.Y.Z`.

## Pull requests

- Keep changes scoped to one behavior or invariant.
- Add focused tests for behavior changes.
- Update public docs or contract docs in the same change as the behavior they describe.
- Do not commit generated outputs, secrets, local config, or build artifacts.
