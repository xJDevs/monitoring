#!/usr/bin/env bash
#
# The whole floor (AGENTS.md, «El código»), in one command. Green at the end of every phase and
# before every commit (.githooks/pre-commit runs it through .agents/hooks/project.conf).

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=/dev/null
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

step() { printf '\n▸ %s\n' "$1"; }

step "format";       cargo fmt --check
step "clippy";       cargo clippy --all-targets --quiet -- -D warnings
step "colors";       bash scripts/check-styles.sh
step "tree";         bash scripts/check-tree.sh
step "duplicates";   npx --yes jscpd@5.4.3 --config .jscpd.json
step "dead deps";    cargo machete
step "secrets";      npx --yes -p secretlint@14.1.0 \
                       secretlint --secretlintignore .gitignore "**/*"
step "tests";        cargo test --quiet

printf '\n✓ check: green\n'
