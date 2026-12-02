#!/bin/bash

set -e

echo "Building release..."

cargo build --release

echo "Preparing release folder..."

rm -rf ../release
mkdir -p ../release

cp target/release/ma_1.exe ../release/
cp config.toml ../release/
cp -r static ../release/

echo "Release ready in ./release"