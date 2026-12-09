#!/bin/sh
# Installs padalshik on Linux and macOS: curl -fsSL <release>/install.sh | sh
# Remove it again with: sh install.sh --uninstall
set -eu

REPO=M4elstr0m/padalshik
BASE=${PADALSHIK_BASE_URL:-https://github.com/$REPO/releases}
PREFIX=${PADALSHIK_PREFIX:-$HOME/.local}
BIN=$PREFIX/bin/padalshik
ENTRY=${XDG_DATA_HOME:-$HOME/.local/share}/applications/padalshik.desktop

die() { echo "install: $*" >&2; exit 1; }

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN" "$ENTRY"
  echo "removed $BIN and its menu entry"
  echo "kept: the data in the cache directory and any PATH line added to your shell profile"
  exit 0
fi

case $(uname -s) in
  Linux) os=linux ;;
  Darwin) os=macos ;;
  *) die "unsupported system $(uname -s): on Windows use install.ps1" ;;
esac
case $(uname -m) in
  x86_64 | amd64) arch=x86_64 ;;
  aarch64 | arm64) arch=aarch64 ;;
  *) die "no build for $(uname -m)" ;;
esac

version=${PADALSHIK_VERSION:-}
if [ -z "$version" ]; then
  tag=$(curl -fsSIL -o /dev/null -w '%{url_effective}' "$BASE/latest") || die "cannot reach GitHub"
  version=${tag##*/v}
fi
asset=padalshik_${version}_${os}_${arch}.tar.gz
url=$BASE/download/v$version

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
echo "downloading padalshik $version for $os $arch"
curl -fsSL "$url/$asset" -o "$work/$asset" || die "cannot download $url/$asset"
curl -fsSL "$url/checksums.txt" -o "$work/checksums.txt" || die "cannot download checksums.txt"

wanted=$(awk -v f="$asset" '$2 == f { print $1 }' "$work/checksums.txt")
[ -n "$wanted" ] || die "no checksum for $asset"
if command -v sha256sum >/dev/null; then got=$(sha256sum "$work/$asset" | cut -d' ' -f1)
else got=$(shasum -a 256 "$work/$asset" | cut -d' ' -f1)
fi
[ "$got" = "$wanted" ] || die "checksum mismatch, nothing was installed"

tar -xzf "$work/$asset" -C "$work"
mkdir -p "$PREFIX/bin"
install -m 755 "$work"/padalshik_*/padalshik "$BIN"
echo "installed $BIN"

if [ "$os" = linux ]; then
  mkdir -p "$(dirname "$ENTRY")"
  cat >"$ENTRY" <<DESKTOP
[Desktop Entry]
Type=Application
Name=padalshik
Comment=CVE scanner: opens the local web UI
Exec=$BIN server --open
Terminal=true
Categories=System;Security;
DESKTOP
  echo "added the application menu entry"
fi

case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *)
    if [ "$os" = macos ]; then profile=$HOME/.zprofile; else profile=$HOME/.profile; fi
    # shellcheck disable=SC2016
    printf '\nexport PATH="%s/bin:$PATH"\n' "$PREFIX" >>"$profile"
    echo "added $PREFIX/bin to PATH in $profile: open a new terminal"
    ;;
esac
echo "try: padalshik update-db && padalshik scan"
