#!/usr/bin/env bash
set -euo pipefail

NAME=padalshik
BRANCH=${RELEASE_BRANCH:-main}
CARGO=${CARGO:-cargo}
TARGETS="x86_64-unknown-linux-musl aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf
  x86_64-pc-windows-gnu x86_64-apple-darwin aarch64-apple-darwin"

usage() {
  cat <<'USAGE'
Usage: scripts/release.sh [options]

Builds release archives into dist/. Nothing leaves this machine unless
--publish is given.

  --publish        tag, push and create the GitHub release with gh
  --draft          create the release as a draft to review on GitHub first
  --yes            do not ask before publishing
  --targets LIST   space separated Rust targets, or "host" (default: all six)
  --skip-checks    skip fmt, clippy and tests
  -h, --help       this text

The version comes from Cargo.toml. A version with a "-" (0.2.0-rc.1) is
published as a pre-release.
USAGE
}

info() { printf '%s\n' "$*" >&2; }
die() { printf 'release: %s\n' "$*" >&2; exit 1; }

publish=false draft=false yes=false checks=true
while [ $# -gt 0 ]; do
  case $1 in
    --publish) publish=true ;;
    --draft) draft=true ;;
    --yes) yes=true ;;
    --skip-checks) checks=false ;;
    --targets) TARGETS=${2:?--targets needs a list}; shift ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; die "unknown option $1" ;;
  esac
  shift
done

cd "$(git rev-parse --show-toplevel)" || die "not inside a git repository"
# shellcheck source=scripts/release-build.sh
source scripts/release-build.sh
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ -n "$version" ] || die "no version in Cargo.toml"
tag=v$version
host=$(rustc -vV | sed -n 's/^host: //p')
[ "$TARGETS" = host ] && TARGETS=$host

preflight() {
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    die "tag $tag exists: raise the version in Cargo.toml"
  fi
  $publish || return 0
  command -v gh >/dev/null || die "gh is not installed"
  gh auth status >/dev/null 2>&1 || die "not logged in: run gh auth login"
  [ -z "$(git status --porcelain)" ] || die "the working tree is not clean"
  [ "$(git branch --show-current)" = "$BRANCH" ] || die "release from $BRANCH"
  git fetch -q origin || die "cannot reach origin"
  if git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null 2>&1; then
    die "tag $tag already exists on origin"
  fi
  git merge-base --is-ancestor HEAD "origin/$BRANCH" || die "push $BRANCH first"
}

run_checks() {
  $checks || return 0
  "$CARGO" fmt --check
  "$CARGO" clippy --all-targets -- -D warnings
  "$CARGO" test
}

preflight
run_checks
epoch=$(git log -1 --format=%ct)
assets=()
rm -rf dist
mkdir -p dist/stage
for target in $TARGETS; do build "$target"; done
rm -rf dist/stage
checksums
info "built $tag in dist/:"
ls -1 dist >&2
