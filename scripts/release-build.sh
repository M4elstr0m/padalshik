# shellcheck shell=bash disable=SC2154
# Sourced by release.sh: NAME, CARGO, host, version, epoch and assets are its.

make_zip() {
  if command -v zip >/dev/null; then zip -qr "$1" "$2"
  elif command -v bsdtar >/dev/null; then bsdtar -a -cf "$1" "$2"
  elif command -v python3 >/dev/null; then python3 -m zipfile -c "$1" "$2"
  else die "need zip, bsdtar or python3 to build the Windows archive"
  fi
}

make_tar() {
  local flags=()
  if tar --version 2>/dev/null | grep -q GNU; then
    flags=(--sort=name --mtime="@$epoch" --owner=0 --group=0 --numeric-owner)
  fi
  tar "${flags[@]+"${flags[@]}"}" -cf - "$2" | gzip -9n >"$1"
}

build() {
  local target=$1 os ext='' arch build_cmd bin base
  case $target in
    *-windows-*) os=windows ext=.exe ;;
    *-apple-darwin) os=macos ;;
    *-linux-*) os=linux ;;
    *) die "unsupported target $target" ;;
  esac
  arch=${target%%-*}
  if [ "$os" = macos ] && [ "$(uname -s)" != Darwin ] && [ -z "${SDKROOT:-}" ]; then
    die "$target needs a macOS SDK to link: build on a Mac, or set SDKROOT to a MacOSX.sdk directory"
  fi
  build_cmd=("$CARGO" build)
  if [ "$target" != "$host" ] && command -v cargo-zigbuild >/dev/null && [ "$CARGO" = cargo ]; then
    build_cmd=("$CARGO" zigbuild)
  fi
  if [ "$CARGO" = cargo ] && command -v rustup >/dev/null &&
    ! rustup target list --installed | grep -qx "$target"; then
    die "missing target: rustup target add $target (see agent/RELEASING.md)"
  fi
  info "building $target"
  "${build_cmd[@]}" --release --locked --target "$target"
  bin=target/$target/release/$NAME$ext
  [ -f "$bin" ] || die "$bin was not produced"
  base=${NAME}_${version}_${os}_${arch}
  mkdir -p "dist/stage/$base"
  cp "$bin" README.md LICENSE "dist/stage/$base/"
  if [ "$os" = windows ]; then
    (cd dist/stage && make_zip "../$base.zip" "$base")
    assets+=("$base.zip")
  else
    (cd dist/stage && make_tar "../$base.tar.gz" "$base")
    assets+=("$base.tar.gz")
  fi
}

checksums() (
  cd dist || exit 1
  if command -v sha256sum >/dev/null; then sha256sum -- "${assets[@]}"
  else shasum -a 256 -- "${assets[@]}"
  fi >checksums.txt
)
