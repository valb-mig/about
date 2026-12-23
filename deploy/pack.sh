#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=$root/release
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

mkdir -p "$out" "$stage/about"
cp "$root/target/release/about" "$root/deploy/app.sh" "$root/deploy/about.desktop" "$stage/about/"
cp "$root/assets/logo/icon.svg" "$stage/about/about.svg"
tar -czf "$out/about-linux-x86_64.tar.gz" -C "$stage" about
cp "$root/deploy/install.sh" "$out/install.sh"

previous=$(git -C "$root" describe --tags --abbrev=0 2>/dev/null || true)
{
  echo '```sh'
  echo 'curl -fsSL https://github.com/valb-mig/about/releases/latest/download/install.sh | bash'
  echo '```'
  echo
  echo '## Mudanças'
  echo
  git -C "$root" log --no-merges --pretty='- %s' ${previous:+$previous..HEAD}
} > "$out/notes.md"
