#!/usr/bin/env sh
set -eu

cd "$(dirname "$0")/.."

for package in core vite react vue svelte; do
    (cd "packages/$package" && npm publish --access public "$@")
done
