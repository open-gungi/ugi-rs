#!/usr/bin/env bash
# Makes src/generated/mod.rs again. Needs jq, cargo-typify 0.6.2 and rustfmt.
# With an argument, writes there instead.
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-src/generated/mod.rs}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

jq -f tools/prepare.jq spec/ugi.types.schema.json > "$work/schema.json"
cargo-typify typify --no-builder --additional-derive PartialEq "$work/schema.json" -o "$work/types.rs"
{
  echo '// Generated from spec/ugi.types.schema.json with cargo-typify 0.6.2: do not edit.'
  echo '// `nix run .#generate`, or tools/generate.sh, makes it again.'
  echo
  # The JSON schema that typify repeats at every type is in spec/.
  sed '/<details><summary>JSON schema/,/<\/details>/d' "$work/types.rs"
} > "$work/mod.rs"
rustfmt --edition 2024 "$work/mod.rs"
cp "$work/mod.rs" "$out"
