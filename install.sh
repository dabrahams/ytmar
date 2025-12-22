#!/usr/bin/env bash
cargo build --release;
if [ ! -d ./bin/ ]; then
    mkdir bin/;
fi
mv ./target/release/ytmarServer ./bin/ytmarServer;