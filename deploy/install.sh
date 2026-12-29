#!/usr/bin/env bash
set -euo pipefail

repo=valb-mig/about
pack=about-linux-x86_64.tar.gz
prefix=$HOME/.local
bin=$prefix/bin/about
lib=$prefix/lib/about
app=$lib/about
entry=$prefix/share/applications/about.desktop
theme=$prefix/share/icons/hicolor
icon=$theme/scalable/apps/io.github.valb-mig.about.svg
data=${XDG_DATA_HOME:-$HOME/.local/share}/about
work=
live=
[ ! -t 1 ] || [ -n "${NO_COLOR:-}" ] || live=1

paint() {
  if [ -n "$live" ]; then printf '\033[%sm%s\033[0m' "$1" "$2"; else printf '%s' "$2"; fi
}

die() {
  printf 'about: %s\n' "$*" >&2
  exit 1
}

need() {
  local tool
  for tool in "$@"; do
    command -v "$tool" >/dev/null || die "falta o comando $tool. Instale e rode de novo."
  done
}

banner() {
  if [ -n "$live" ]; then
    printf '\033[38;2;124;159;247m'
    cat <<'ART'

         _                 _
    __ _| |__   ___  _   _| |_
   / _` | '_ \ / _ \| | | | __|
  | (_| | |_) | (_) | |_| | |_
   \__,_|_.__/ \___/ \__,_|\__|
ART
    printf '\033[0m\n'
  fi
  printf '  %s\n' "$1"
  [ -z "$live" ] || echo
}

step() {
  local label=$1 pid spin="|/-\\" turn=0
  shift
  if [ -z "$live" ]; then
    printf '  %s\n' "$label"
    "$@" >"$work/log" 2>&1 || { cat "$work/log" >&2; die "parou em: $label."; }
    return
  fi
  "$@" >"$work/log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    printf '\r  %s  %s' "${spin:turn++%4:1}" "$label"
    sleep 0.1
  done
  if wait "$pid"; then
    printf '\r  %s %s\n' "$(paint 32 ok)" "$label"
  else
    printf '\r  %s  %s\n' "$(paint 31 x)" "$label"
    cat "$work/log" >&2
    die "parou em: $label."
  fi
}

latest() {
  curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest"
}

download() {
  local bar=-sS
  [ -z "$live" ] || bar=--progress-bar
  printf '  Baixando\n'
  curl -fL "$bar" "https://github.com/$repo/releases/download/$1/$pack" -o "$work/$pack" ||
    die 'não deu para baixar. Confira a internet e rode de novo.'
}

place() {
  install -Dm755 "$work/about/about" "$app"
  install -Dm755 "$work/about/app.sh" "$bin"
}

enlist() {
  sed "s#__BIN__#$bin#" "$work/about/about.desktop" | install -Dm644 /dev/stdin "$entry"
  install -Dm644 "$work/about/about.svg" "$icon"
  touch "$theme"
  refresh
}

refresh() {
  if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$(dirname "$entry")" || true
  fi
}

packages() {
  local id
  id=$(. /etc/os-release 2>/dev/null && echo "${ID:-} ${ID_LIKE:-}")
  case "$id" in
    *arch*) echo 'sudo pacman -S libxcb libxkbcommon libxkbcommon-x11 vulkan-icd-loader' ;;
    *debian* | *ubuntu*) echo 'sudo apt install libxcb1 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 libvulkan1' ;;
    *fedora* | *rhel*) echo 'sudo dnf install libxcb libxkbcommon libxkbcommon-x11 vulkan-loader' ;;
  esac
}

lacks() {
  local missing hint path
  missing=$(ldd "$app" 2>&1 | grep 'not found' || true)
  case "$missing" in
    *GLIBC*) printf '\nFalta uma glibc mais nova: o about precisa da 2.39 (Ubuntu 24.04, Fedora 40, Arch).\n' >&2 ;;
    ?*)
      printf '\nFalta no sistema:\n%s\n' "$missing" >&2
      hint=$(packages)
      [ -z "$hint" ] || printf 'Instale com:\n  %s\n' "$hint" >&2
      ;;
  esac
  for path in "$prefix/bin/claude" "$HOME/.opencode/bin/opencode" "$(command -v claude || true)" "$(command -v opencode || true)"; do
    [ ! -x "$path" ] || return 0
  done
  printf '\nFalta um agente para conversar. Instale um deles:\n' >&2
  printf '  Claude Code: curl -fsSL https://claude.ai/install.sh | bash\n' >&2
  printf '  opencode:    curl -fsSL https://opencode.ai/install | bash\n' >&2
}

add() {
  local here root tag version
  [ "$(uname -sm)" = "Linux x86_64" ] || die 'só há versão para Linux x86_64.'
  need tar setsid install sed
  here=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)
  if [ -f "$here/pack.sh" ] && [ -f "$here/../Cargo.toml" ]; then
    root=$(cd "$here/.." && pwd)
    need just
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
    banner "about $version, deste repositório"
    just --justfile "$root/justfile" build
    step Empacotando "$root/deploy/pack.sh"
    cp "$root/release/$pack" "$work/$pack"
  else
    need curl
    tag=$(latest) || die 'não deu para falar com o GitHub. Confira a internet e rode de novo.'
    tag=${tag##*/}
    banner "about ${tag#v}"
    download "$tag"
  fi
  step Extraindo tar -xzf "$work/$pack" -C "$work"
  step Instalando place
  step 'Criando a entrada no menu' enlist
  printf '\nPronto. Abra o about pelo menu de aplicativos ou rode: about\n'
  lacks
  case ":$PATH:" in
    *":$prefix/bin:"*) ;;
    *) printf '\nPara usar o comando about, ponha %s no PATH.\n' "$prefix/bin" >&2 ;;
  esac
}

erase() {
  rm -rf "$lib"
  rm -f "$bin" "$entry" "$icon"
  refresh
}

remove() {
  [ -e "$app" ] || [ -e "$bin" ] || die 'não achei o about instalado.'
  banner 'Desinstalando o about'
  if [ -x "$app" ] && ! "$app" --quit; then
    die 'o about continua aberto. Feche e rode de novo.'
  fi
  step Removendo erase
  printf '\nabout removido. Suas conversas continuam em %s\n' "$data"
}

main() {
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  case "${1:-}" in
    '') add ;;
    --remove) remove ;;
    *) die "não conheço $1. Use --remove para desinstalar." ;;
  esac
}

main "$@"
