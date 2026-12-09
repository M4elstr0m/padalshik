#!/usr/bin/env bash
# Installs a built release in a Debian slim container, scans it, and proves the
# scan wrote nothing outside the cache. Needs dist/ from release.sh and a container
# runtime: `sudo scripts/test-debian.sh`, or rootless `DOCKER=podman scripts/test-debian.sh`.
set -euo pipefail
cd "$(dirname "$0")/.."

docker=${DOCKER:-docker}
image=${IMAGE:-docker.io/library/debian:stable-slim}
diffs=$(mktemp -d)
name=padalshik-test
arch=$(uname -m)
candidates=(dist/padalshik_*_linux_"$arch".tar.gz)
asset=${candidates[0]}
[ -f "$asset" ] || { echo "no dist/padalshik_*_linux_$arch.tar.gz: run scripts/release.sh first" >&2; exit 1; }
version=$(basename "$asset" | cut -d_ -f2)

"$docker" rm -f "$name" >/dev/null 2>&1 || true
trap '"$docker" rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$diffs"' EXIT
"$docker" run -d --name "$name" "$image" sleep infinity >/dev/null
run() { "$docker" exec -e HOME=/root "$name" "$@"; }

"$docker" exec "$name" sh -c 'apt-get update -qq && apt-get install -y -qq curl ca-certificates tar >/dev/null'
"$docker" exec "$name" mkdir -p "/rel/download/v$version"
"$docker" cp "$asset" "$name:/rel/download/v$version/"
"$docker" cp dist/checksums.txt "$name:/rel/download/v$version/"
"$docker" cp dist/install.sh "$name:/install.sh"

echo "== install"
run env PADALSHIK_BASE_URL=file:///rel PADALSHIK_VERSION="$version" PATH=/usr/bin:/bin sh /install.sh
run sh -c '/root/.local/bin/padalshik --version'

home=$(getent passwd "${SUDO_USER:-$USER}" | cut -d: -f6)
host_cache=${CACHE:-$home/.cache/padalshik}
if [ -z "${FRESH_DB:-}" ] && [ -d "$host_cache" ]; then
  echo "== NVD data copied from $host_cache (FRESH_DB=1 downloads it instead)"
  run mkdir -p /root/.cache
  "$docker" cp "$host_cache" "$name:/root/.cache/padalshik"
else
  echo "== update-db"
  run /root/.local/bin/padalshik update-db
fi
echo "== baseline of the filesystem"
"$docker" diff "$name" | sort >"$diffs/before"

echo "== scan (table, privesc, json)"
table=$(run /root/.local/bin/padalshik scan -q --no-color)
printf '%s\n' "$table" | sed -n 1,12p
privesc=$(run /root/.local/bin/padalshik scan -q --privesc)
printf 'privesc ids: %s\n' "$(printf '%s\n' "$privesc" | grep -c .)"
printf '%s\n' "$privesc" | sed -n 1,5p
json=$(run /root/.local/bin/padalshik scan -q --json)
printf 'json bytes: %s\n' "${#json}"
"$docker" diff "$name" | sort >"$diffs/after"

echo "== changes made by the scans (expect only the cache and history)"
comm -13 "$diffs/before" "$diffs/after"
echo "== uninstall"
run sh /install.sh --uninstall
