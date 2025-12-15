#!/usr/bin/env bash
cargo build --release;
mkdir bin/;
mv ./target/release/ytmarServer ./bin/ytmarServer;