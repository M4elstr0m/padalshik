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

notes() {
  scripts/release-notes.sh "$prev"
  printf "\nVerify a download with \`sha256sum -c checksums.txt\`.\n"
  if [ -n "$repo_url" ] && [ -n "$prev" ]; then
    printf '\n[Full changelog](%s/compare/%s...%s)\n' "$repo_url" "$prev" "$tag"
  fi
}

publish_release() {
  local repo flags=() answer
  repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
  info "release $tag of $repo: ${#assets[@]} archives and checksums.txt"
  if $draft; then flags+=(--draft); fi
  case $version in *-*) flags+=(--prerelease) ;; esac
  if ! $yes; then
    (: </dev/tty) 2>/dev/null || die "no terminal to ask on: pass --yes"
    read -r -p "Tag and publish on $repo? [y/N] " answer </dev/tty
    [ "$answer" = y ] || [ "$answer" = Y ] || die "cancelled"
  fi
  git tag -a "$tag" -m "$NAME $version"
  git push origin "$tag"
  if ! (cd dist && gh release create "$tag" "${assets[@]}" checksums.txt install.sh install.ps1 \
    --title "$NAME $tag" --notes-file RELEASE_NOTES.md --verify-tag \
    "${flags[@]+"${flags[@]}"}"); then
    die "$tag was pushed but the release failed: fix the cause, then run gh release create $tag with the files in dist/"
  fi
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
cp scripts/install/install.sh scripts/install/install.ps1 dist/
prev=$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)
repo_url=
if $publish; then repo_url=$(gh repo view --json url --jq .url); fi
notes >dist/RELEASE_NOTES.md
info "built $tag in dist/:"
ls -1 dist >&2
if $publish; then
  publish_release
else
  info "dry run: nothing was tagged or pushed. Publish with: scripts/release.sh --publish [--draft]"
fi
