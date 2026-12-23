#!/bin/sh
set -eu

if [ $# -gt 1 ]; then
  echo "uso: about [pasta]" >&2
  exit 2
fi
if [ $# -eq 1 ] && [ ! -d "$1" ]; then
  echo "about: não é uma pasta: $1" >&2
  exit 1
fi

root=$(dirname "$(readlink -f "$0")")/..
exec setsid -f "$root/lib/about/about" "$@" </dev/null >/dev/null 2>&1
