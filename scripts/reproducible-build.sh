#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-1767139200}"
bash scripts/build-web.sh >/dev/null
first=$(sha256sum dist/index.html | awk '{print $1}')
bash scripts/build-web.sh >/dev/null
second=$(sha256sum dist/index.html | awk '{print $1}')
echo "build1 $first"
echo "build2 $second"
if [ "$first" != "$second" ]; then
  echo "reproducible build check FAILED" >&2
  exit 1
fi
echo "reproducible build check passed"
