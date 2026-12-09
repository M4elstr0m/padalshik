#!/usr/bin/env bash
# Installs a built release in a Debian slim container, scans it, and proves the
# scan wrote nothing outside the cache: needs docker and dist/ from release.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

image=${IMAGE:-debian:stable-slim}
name=padalshik-test
arch=$(uname -m)
candidates=(dist/padalshik_*_linux_"$arch".tar.gz)
asset=${candidates[0]}
[ -f "$asset" ] || { echo "no dist/padalshik_*_linux_$arch.tar.gz: run scripts/release.sh first" >&2; exit 1; }
version=$(basename "$asset" | cut -d_ -f2)

docker rm -f "$name" >/dev/null 2>&1 || true
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
docker run -d --name "$name" "$image" sleep infinity >/dev/null
run() { docker exec -e HOME=/root "$name" "$@"; }

docker exec "$name" sh -c 'apt-get update -qq && apt-get install -y -qq curl ca-certificates tar >/dev/null'
docker exec "$name" mkdir -p "/rel/download/v$version"
docker cp "$asset" "$name:/rel/download/v$version/"
docker cp dist/checksums.txt "$name:/rel/download/v$version/"
docker cp dist/install.sh "$name:/install.sh"

echo "== install"
run env PADALSHIK_BASE_URL=file:///rel PADALSHIK_VERSION="$version" PATH=/usr/bin:/bin sh /install.sh
run sh -c '/root/.local/bin/padalshik --version'

echo "== update-db, then the baseline of the filesystem"
run /root/.local/bin/padalshik update-db
docker diff "$name" | sort >/tmp/padalshik-diff-before

echo "== scan (inventory, privesc, json)"
run /root/.local/bin/padalshik scan -q --no-color | head -12
run /root/.local/bin/padalshik scan -q --privesc | head -5
run sh -c '/root/.local/bin/padalshik scan -q --json | head -c 200'; echo
docker diff "$name" | sort >/tmp/padalshik-diff-after

echo "== changes made by the scans (expect only the cache and history)"
comm -13 /tmp/padalshik-diff-before /tmp/padalshik-diff-after
echo "== uninstall"
run sh /install.sh --uninstall
