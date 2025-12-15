#!/usr/bin/env bash
cargo build --release;
mkdir bin/;
mv ./target/release/ytmar-server ./bin/ytmar-server;