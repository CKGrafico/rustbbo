#!/usr/bin/env bash
set -euo pipefail

version="${1#v}"
notes="$2"
folder="${3:-changelog}"

shopt -s nullglob
translations=("$folder/$version".*.md)
if [ ${#translations[@]} -eq 0 ]; then
  echo "::warning::$folder/$version.es.md is missing: the release is only in English"
fi
for translation in "${translations[@]}"; do
  if ! head -n 1 "$translation" | grep -q '^## '; then
    echo "::error::$translation has to begin with the name of its language, such as ## Español"
    exit 1
  fi
  printf '\n\n' >> "$notes"
  cat "$translation" >> "$notes"
done
