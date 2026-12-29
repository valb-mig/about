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
changes() {
  git -C "$root" log --no-merges --pretty=%s ${previous:+"$previous..HEAD"} |
    sed -nE "s/^$1(\([^)]*\))?!?: (.)/- \u\2/p"
}

section() {
  [ -z "$2" ] || printf '### %s\n\n%s\n\n' "$1" "$2"
}

{
  cat <<'EOF'
No Linux:

```sh
curl -fsSL https://github.com/valb-mig/about/releases/latest/download/install.sh | bash
```

No Windows, baixe o [`about-setup.exe`](https://github.com/valb-mig/about/releases/latest/download/about-setup.exe) ou rode no PowerShell:

```powershell
irm https://raw.githubusercontent.com/valb-mig/about/main/deploy/install.ps1 | iex
```

O instalador ainda não é assinado, então o SmartScreen pode avisar: "Mais informações", "Executar assim mesmo".

## Mudanças

EOF
  section Novo "$(changes feat)"
  section Corrigido "$(changes fix)"
} > "$out/notes.md"
