#!/bin/sh
set -e
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
