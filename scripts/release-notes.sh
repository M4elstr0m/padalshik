#!/usr/bin/env bash
# Release notes from conventional commits since a tag (default: the latest one).
# Usage: scripts/release-notes.sh [PREVIOUS_TAG]
set -euo pipefail

prev=${1-$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)}
range=HEAD
[ -n "$prev" ] && range=$prev..HEAD

bang='^[a-z]+(\([^)]*\))?!:'
breaking='' features='' fixes='' perf='' refactors=''
while IFS=$'\t' read -r sha subject; do
  [[ $subject == *": "* ]] || continue
  line="- ${subject#*: } ($sha)"$'\n'
  if [[ $subject =~ $bang ]]; then
    breaking+=$line
    continue
  fi
  case ${subject%%[:(!]*} in
    feat) features+=$line ;;
    fix) fixes+=$line ;;
    perf) perf+=$line ;;
    refactor) refactors+=$line ;;
  esac
done < <(git log --no-merges --format='%h%x09%s' "$range")

section() {
  if [ -n "$2" ]; then printf '### %s\n\n%s\n' "$1" "$2"; fi
}

all=$breaking$features$fixes$perf$refactors
section "Breaking changes" "$breaking"
section "Features" "$features"
section "Fixes" "$fixes"
section "Performance" "$perf"
section "Refactoring" "$refactors"
if [ -z "$all" ]; then echo "No user-facing changes."; fi
