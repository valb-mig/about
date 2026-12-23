#!/usr/bin/env bash
set -euo pipefail

repo=valb-mig/about
pack=about-linux-x86_64.tar.gz
prefix=$HOME/.local
bin=$prefix/bin/about
app=$prefix/lib/about/about
entry=$prefix/share/applications/about.desktop
theme=$prefix/share/icons/hicolor
icon=$theme/scalable/apps/io.github.valb-mig.about.svg
here=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

need() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null || { echo "about: falta $tool" >&2; exit 1; }
  done
}

need tar setsid
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "about: só há versão para Linux x86_64" >&2; exit 1; }

if [ -f "$here/pack.sh" ] && [ -f "$here/../Cargo.toml" ]; then
  root=$(cd "$here/.." && pwd)
  need just
  just --justfile "$root/justfile" build
  "$root/deploy/pack.sh"
  tar -xzf "$root/release/$pack" -C "$work" --strip-components=1
else
  need curl
  curl -fsSL "https://github.com/$repo/releases/latest/download/$pack" | tar -xz -C "$work" --strip-components=1
fi

install -Dm755 "$work/about" "$app"
install -Dm755 "$work/app.sh" "$bin"
sed "s#__BIN__#$bin#" "$work/about.desktop" | install -Dm644 /dev/stdin "$entry"
install -Dm644 "$work/about.svg" "$icon"
touch "$theme"
if command -v update-desktop-database >/dev/null; then
  update-desktop-database "$(dirname "$entry")" || true
fi

echo "about instalado em $bin"
missing=$(ldd "$app" 2>&1 | grep 'not found' || true)
[ -z "$missing" ] || printf 'about: falta no sistema:\n%s\n' "$missing" >&2
agent=
for path in "$prefix/bin/claude" "$HOME/.opencode/bin/opencode" "$(command -v claude || true)" "$(command -v opencode || true)"; do
  [ ! -x "$path" ] || agent=$path
done
[ -n "$agent" ] || echo "about: instale o Claude Code ou o opencode para conversar com um agente" >&2
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) echo "about: ponha $prefix/bin no PATH para usar o comando about" >&2 ;;
esac
