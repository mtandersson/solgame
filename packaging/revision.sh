#!/usr/bin/env bash
# Print the commit that a build comes from, or nothing when its files are changed
# or the source is not from Git. Then the licence page gets no link to a commit.
if changes=$(git status --porcelain --untracked-files=no 2>/dev/null) && [[ -z $changes ]]; then
    git rev-parse HEAD
fi
