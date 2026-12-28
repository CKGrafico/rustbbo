#!/usr/bin/env bash
set -euo pipefail

version="${1#v}"
notes="$2"
folder="${3:-changelog}"
english="$folder/$version.en.md"

check() {
  if ! head -n 1 "$1" | grep -q '^## '; then
    echo "::error::$1 has to begin with the name of its language, such as ## Español"
    exit 1
  fi
}

if [ -f "$english" ]; then
  check "$english"
  cat "$english" > "$notes"
else
  echo "::warning::$english is missing: the English notes are the titles of the commits"
fi
if [ ! -f "$folder/$version.es.md" ]; then
  echo "::warning::$folder/$version.es.md is missing: the release has no Spanish"
fi

shopt -s nullglob
for translation in "$folder/$version".*.md; do
  [ "$translation" != "$english" ] || continue
  check "$translation"
  printf '\n\n' >> "$notes"
  cat "$translation" >> "$notes"
done
