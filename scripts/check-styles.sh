#!/usr/bin/env bash
#
# No loose colors (AGENTS.md, «El código», rule 3): outside src/theme.rs there is no `Color32::`
# (neither `Color32::from_rgb` nor a named one like `Color32::RED`), no `Rgba`, no `from_rgb`/`from_gray`
# and no hex color. Every color has a role in the theme.
# Exits 0 when clean; otherwise lists each line and exits 1.

set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2

found=$(grep -rnE 'Color32::|\bColor::|\bRgba\b|from_rgb\(|from_gray|"#[0-9a-fA-F]{3,8}"' src --include='*.rs' | grep -v '^src/theme\.rs:')

if [ -n "$found" ]; then
  printf '%s\n' "$found" | sed 's/^/  ✗ /'
  echo "check-styles: colors outside src/theme.rs — give each one a role in the theme" >&2
  exit 1
fi
echo "check-styles: ok"
