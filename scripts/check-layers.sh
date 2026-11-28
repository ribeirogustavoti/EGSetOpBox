#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Layering gate (Chat Master D-178, D-179).
# Reads `cargo metadata --no-deps` and fails when
#   1. egsob-app depends on an egsob-* crate other than egsob-core, or
#   2. a service crate (every egsob-* crate except egsob-app and egsob-core)
#      depends on any egsob-* crate.
# Normal, dev and build dependencies all count; external crates are not checked.
# Exits 1 and prints every violation if any is found.

set -euo pipefail

# shellcheck disable=SC2016 # $crate and $(…) belong to jq, not to the shell
readonly FILTER='
  .packages[]
  | .name as $crate
  | .dependencies[]
  | select(.name | startswith("egsob-"))
  | select(
      if $crate == "egsob-app" then .name != "egsob-core"
      elif $crate == "egsob-core" then false
      else true
      end)
  | "\($crate) -> \(.name) (\(.kind // "normal"))"'

require_tools() {
    local tool
    for tool in cargo jq; do
        if ! command -v "$tool" >/dev/null 2>&1; then
            echo "check-layers: required tool '$tool' not found" >&2
            exit 2
        fi
    done
}

main() {
    require_tools
    local root violations line
    root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
    violations="$(cargo metadata --no-deps --format-version 1 \
        --manifest-path "$root/Cargo.toml" | jq -r "$FILTER")"
    if [[ -n "$violations" ]]; then
        while IFS= read -r line; do
            echo "FAIL layering: $line"
        done <<<"$violations"
        echo "check-layers: FAILED"
        exit 1
    fi
    echo "check-layers: OK"
}

main "$@"
