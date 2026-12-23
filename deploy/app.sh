#!/bin/sh
set -eu

app=$(dirname "$(readlink -f "$0")")/../lib/about/about
if [ $# -eq 0 ] || { [ $# -eq 1 ] && [ "$1" != mcp ] && [ -d "$1" ]; }; then
  exec setsid -f "$app" "$@" </dev/null >/dev/null 2>&1
fi
exec "$app" "$@"
