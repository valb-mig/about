#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
sed -n 's/^version = "\(.*\)"$/version=\1/p' "$root/Cargo.toml" | head -1
