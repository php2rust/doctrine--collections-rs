#!/usr/bin/env bash
# Record Doctrine Collections vectors with the pinned PHP oracle.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
export MSYS_NO_PATHCONV=1
[[ -d upstream/doctrine/collections ]] || { echo "Fetch upstream first" >&2; exit 1; }
mkdir -p oracle/out
out=crates/php2rust-doctrine-collections/tests/data/doctrine_collections.json
tmp=$(mktemp -p oracle/out)
trap 'rm -f "$tmp"' EXIT
docker compose -f oracle/compose.yaml run --rm -T php oracle/recorders/doctrine_collections.php > "$tmp"
python -c 'import json,sys; json.load(open(sys.argv[1], encoding="utf-8"))' "$tmp"
mv "$tmp" "$out"
