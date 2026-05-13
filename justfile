set shell := ["powershell.exe", "-NoLogo", "-Command"]

check:
    cargo clippy --workspace --all-targets -- -D warnings

check-ai:
    cargo clippy --workspace --all-targets --features codefold/ai -- -D warnings

test:
    cargo test --workspace

test-ai:
    cargo test --workspace --features codefold/ai

fmt:
    cargo fmt --all

fix:
    cargo fmt --all
    cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged

run *args:
    cargo run -p codefold {{args}}

run-ai *args:
    cargo run -p codefold --features ai -- {{args}}

install:
    cargo build --release --locked -p codefold; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; $bin = Join-Path $env:USERPROFILE '.cargo\bin'; New-Item -ItemType Directory -Force -Path $bin | Out-Null; Copy-Item -Force 'target\release\codefold.exe' (Join-Path $bin 'codefold.exe')

install-ai:
    cargo build --release --locked -p codefold --features ai; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; $bin = Join-Path $env:USERPROFILE '.cargo\bin'; New-Item -ItemType Directory -Force -Path $bin | Out-Null; Copy-Item -Force 'target\release\codefold.exe' (Join-Path $bin 'codefold.exe')

install-cargo:
    cargo install --path crates/codefold-cli --locked --force

install-cargo-ai:
    cargo install --path crates/codefold-cli --locked --force --features ai

snapshot:
    cargo insta test --workspace --accept
