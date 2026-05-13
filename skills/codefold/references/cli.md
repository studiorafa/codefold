# CodeFold CLI Recipes

## Core loop

```bash
codefold file.py
codefold file.py --get 1
codefold file.py --inline 1
```

## Pockets

```bash
codefold file.py --get 1,3-5
codefold file.py --inline 2
```

## Visibility

```bash
codefold file.py --depth 1
codefold file.py --range 10:80
codefold file.py --max-chars 4000
codefold file.py --line-numbers
```

## Include filters

```bash
codefold app.py --contains "return"
codefold app.py --starts "def "
codefold app.py --ends ";"
codefold app.py --matches "return .*;"
```

## Exclude filters

```bash
codefold app.py --exclude "debug"
codefold app.py --exclude-starts "--"
codefold app.py --exclude-matches "console\\.log"
```

## Agent output

```bash
codefold file.rs --format json
codefold file.rs --format json --line-numbers
```

Use JSON when pocket IDs, line ranges, or metadata need machine-readable handling.

## Optional AI

```bash
codefold file.rs --ai-label
codefold file.rs --ask "where are retries handled?"
codefold file.rs --ai-label --ask "which pocket should I inspect?"
```

Ask first. AI features may send folded or packed code context to the configured provider.
