#!/usr/bin/env bash
# Check that a packaged Solgame opens its window. Run it under xvfb-run.
set -euo pipefail
"$@" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
timeout 30 xdotool search --sync --onlyvisible --name '^Solgame$'
sleep 2
kill -0 "$pid"
