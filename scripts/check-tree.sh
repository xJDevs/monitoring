#!/usr/bin/env bash
#
# The fixed tree (AGENTS.md, «El código», rules 1 and 4):
#   - the repo root holds only configuration and documents: nothing loose;
#   - src/ holds main.rs, theme.rs and the five folders, and only .rs files;
#   - no .rs file goes past 300 lines.
# Exits 0 when everything is in place; otherwise lists what is not and exits 1.

set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2

MAX_LINES=300
problems=0
miss() { printf '  ✗ %s\n' "$1"; problems=$((problems + 1)); }

files=$(git ls-files --cached --others --exclude-standard)

# The root: configuration, documents and the known folders.
for entry in $(printf '%s\n' "$files" | cut -d/ -f1 | sort -u); do
  case "$entry" in
    src | scripts | assets | .github | .githooks | .agents | .codex | .claude) ;;
    Cargo.toml | Cargo.lock | clippy.toml | rustfmt.toml | .jscpd.json | .secretlintrc.json) ;;
    .gitignore | .mcp.json | LICENSE | *.md) ;;
    *) miss "'$entry' does not belong in the root: move it to its folder or delete it" ;;
  esac
done

# src/: the fixed folders, only Rust.
for file in $(printf '%s\n' "$files" | grep '^src/'); do
  case "$file" in
    src/main.rs | src/theme.rs) ;;
    src/domain/*.rs | src/system/*.rs | src/ui/*.rs | src/mcp/*.rs | src/config/*.rs) ;;
    src/domain/*/*.rs | src/system/*/*.rs | src/ui/*/*.rs | src/mcp/*/*.rs | src/config/*/*.rs) ;;
    *) miss "'$file' is outside the tree of src/ (AGENTS.md, «El código», rule 1)" ;;
  esac
  if [ -f "$file" ] && [ "${file##*.}" = rs ]; then
    lines=$(wc -l <"$file" | tr -d ' ')
    [ "$lines" -le "$MAX_LINES" ] || miss "'$file' has $lines lines (max $MAX_LINES): split it by what it does"
  fi
done

if [ "$problems" -gt 0 ]; then
  echo "check-tree: $problems problem(s)" >&2
  exit 1
fi
echo "check-tree: ok"
