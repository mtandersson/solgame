#!/usr/bin/env bash
# Print docs=true when every changed file in a git range is documentation that
# neither the program nor its packages contain. An unknown range gives false.
set -euo pipefail
docs=false
if files=$(git diff --no-renames --name-only "$1" --) && [[ -n $files ]] &&
    ! grep -qvE '^(docs/[^/]+\.md|[^/]+\.md)$' <<< "$files"; then
    docs=true
fi
echo "docs=$docs"
