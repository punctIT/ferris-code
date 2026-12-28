#!/usr/bin/env bash
cd "$(dirname "$0")/../.." || exit 1
broken=0

report() {
  [ -z "$2" ] && return
  printf '%s\n%s\n\n' "$1" "$2"
  broken=1
}

report "The code has no comments. What names can't say goes in docs/developing:" \
  "$(grep -rnE '^\s*(//|/\*)' crates --include='*.rs' --include='*.wgsl')"
report "A folder has seven files at most. Group these by what they are about:" \
  "$(find crates docs assets -type f -printf '%h\n' | sort | uniq -c | awk '$1 > 7')"
report "A file of code has 350 lines at most. Make these a folder with one file for each part:" \
  "$(find crates -name '*.rs' -exec wc -l {} + | awk '$1 > 350 && $2 != "total"')"

[ "$broken" = 0 ] && echo "The rules are kept."
exit "$broken"
