#!/bin/sh
# Installs padalshik on Linux and macOS: curl -fsSL <release>/install.sh | sh
# As root it installs system-wide (/usr/local). Remove it again with `padalshik uninstall`
# or: sh install.sh --uninstall
set -eu

REPO=M4elstr0m/padalshik
BASE=${PADALSHIK_BASE_URL:-https://github.com/$REPO/releases}
SYSTEM=
if [ "$(id -u)" = 0 ] && [ -z "${PADALSHIK_PREFIX:-}" ]; then SYSTEM=1; fi
if [ -n "$SYSTEM" ]; then PREFIX=/usr/local; else PREFIX=${PADALSHIK_PREFIX:-$HOME/.local}; fi
BIN=$PREFIX/bin/padalshik
if [ -n "$SYSTEM" ]; then ENTRY=/usr/local/share/applications/padalshik.desktop
else ENTRY=${XDG_DATA_HOME:-$HOME/.local/share}/applications/padalshik.desktop
fi

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  green=$(printf '\033[1;32m'); yellow=$(printf '\033[1;33m'); red=$(printf '\033[1;31m')
  cyan=$(printf '\033[1;36m'); dim=$(printf '\033[2m'); off=$(printf '\033[0m')
else
  green=; yellow=; red=; cyan=; dim=; off=
fi
ok() { printf ' %s✓%s %s\n' "$green" "$off" "$*"; }
step() { printf ' %s›%s %s\n' "$cyan" "$off" "$*"; }
warn() { printf ' %s!%s %s\n' "$yellow" "$off" "$*"; }
die() { printf ' %s✗%s %s\n' "$red" "$off" "$*" >&2; exit 1; }

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN" "$ENTRY"
  ok "removed $BIN and its menu entry"
  step "kept: the data in the cache directory and any PATH line added to your shell profile"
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
step "downloading padalshik $version for $os $arch"
curl -fsSL "$url/$asset" -o "$work/$asset" || die "cannot download $url/$asset"
curl -fsSL "$url/checksums.txt" -o "$work/checksums.txt" || die "cannot download checksums.txt"

wanted=$(awk -v f="$asset" '$2 == f { print $1 }' "$work/checksums.txt")
[ -n "$wanted" ] || die "no checksum for $asset"
if command -v sha256sum >/dev/null; then got=$(sha256sum "$work/$asset" | cut -d' ' -f1)
else got=$(shasum -a 256 "$work/$asset" | cut -d' ' -f1)
fi
[ "$got" = "$wanted" ] || die "checksum mismatch, nothing was installed"
step "checksum verified"

tar -xzf "$work/$asset" -C "$work"
mkdir -p "$PREFIX/bin"
install -m 755 "$work"/padalshik_*/padalshik "$BIN"
ok "installed $BIN"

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
  ok "added the application menu entry"
fi

case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *)
    if [ "$os" = macos ]; then profile=$HOME/.zprofile; else profile=$HOME/.profile; fi
    # shellcheck disable=SC2016
    printf '\nexport PATH="%s/bin:$PATH"\n' "$PREFIX" >>"$profile"
    ok "added $PREFIX/bin to PATH in $profile: open a new terminal"
    ;;
esac
if [ -z "$SYSTEM" ]; then
  warn "sudo cannot see $PREFIX/bin: use sudo \"\$(command -v padalshik)\" scan, or install system-wide:"
  step "curl -fsSL $BASE/latest/download/install.sh | sudo sh"
fi
step "next: padalshik update-db && padalshik scan   (remove it with: padalshik uninstall)"
