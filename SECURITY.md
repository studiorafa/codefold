# Security Policy

## Supported Versions

`codefold` is pre-1.0. Security fixes are supported for the latest `0.1.x` line only.

## Reporting a Vulnerability

Use GitHub private vulnerability reporting if it is enabled for this repository.

If private reporting is not available, open a minimal public issue asking the maintainer for a secure reporting channel. Do not include exploit details, secrets, API keys, or private source code in a public issue.

## Scope

Security-sensitive areas include:

- source-file reading and path handling
- optional AI provider requests
- credential storage and key redaction
- JSON/text output that could expose hidden source or secrets
- CI, release, and dependency update configuration
