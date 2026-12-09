#!/usr/bin/env bash
set -euo pipefail

# replace this with however you want to run woosh
cargo run --manifest-path ../Cargo.toml --features cli -- -o src/main.rs -- src/_main.qmd

cargo run >src/main.ipynb
