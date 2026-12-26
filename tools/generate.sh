#!/usr/bin/env bash
# Makes src/generated/mod.rs again. Needs jq, cargo-typify 0.6.2 and rustfmt.
# With an argument, writes there instead.
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-src/generated/mod.rs}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# What only engines send. A new field or kind there must not break the programs that read it.
sent_by_engines='EngineError|EngineInfo|EngineOption|ErrorData|ErrorKind|InitializeResult|LegalMovesResult|Line|ProgressParams|Score|SearchResult|Stats|Status|StatusReason|StopResult|SupportedRules'
# What may get new values. Programs name them, and seldom take all of them apart.
open_ended='Format|RulesetSettingsBetrayal|RulesetSettingsDraftDone|RulesetSettingsDraftEnd|RulesetSettingsFirstMove'

jq --slurpfile docs tools/docs.json -f tools/prepare.jq spec/ugi.types.schema.json > "$work/schema.json"
cargo-typify typify --no-builder --additional-derive PartialEq "$work/schema.json" -o "$work/types.rs"
{
  echo '// Generated from spec/ugi.types.schema.json with cargo-typify 0.6.2: do not edit.'
  echo '// `nix run .#generate`, or tools/generate.sh, makes it again.'
  echo
  # The JSON schema that typify repeats at every type is in spec/.
  sed '/<details><summary>JSON schema/,/<\/details>/d' "$work/types.rs" |
    awk -v names="$sent_by_engines|$open_ended" \
      '$0 ~ "^pub (struct|enum) (" names ") " { print "#[non_exhaustive]" } { print }'
} > "$work/mod.rs"
rustfmt --edition 2024 "$work/mod.rs"
cp "$work/mod.rs" "$out"
