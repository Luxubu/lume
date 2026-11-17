#!/usr/bin/env bash
# A review program that uses the postgres package, run as the suite runs
# any review program: what `lume run` writes, then its exit code. Against
# the server LUME_PG_URL names, or the one on 127.0.0.1:5440 that
# examples/postgres_demo/check.sh describes; "skipped" where there is none.
LUME="$1"
file="$2"
url="${LUME_PG_URL:-postgresql://lume:lume@127.0.0.1:5440/lume}"
hostport=$(printf '%s' "$url" | sed -E 's#^[a-z]+://([^@]*@)?([^/:]+)(:([0-9]+))?.*#\2 \4#')
set -- $hostport
if ! python3 -c "import socket,sys; socket.create_connection((sys.argv[1], int(sys.argv[2] or 5432)), timeout=2)" "$1" "${2:-5432}" 2>/dev/null; then
  echo "skipped: no PostgreSQL to try (set LUME_PG_URL)"; exit 0
fi
out=$(LUME_PG_URL="$url" "$LUME" run "$file" 2>&1)
code=$?
printf '%s\nexit: %s\n' "$out" "$code"
