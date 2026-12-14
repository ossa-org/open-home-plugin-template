#!/bin/sh
# Gives the template the name of your plugin: scripts/rename.sh "Open Fan"
set -eu

name=${1:?"Give the name of your plugin, such as \"Open Fan\""}
case "$name" in
    *[!A-Za-z0-9\ ]* | [!A-Za-z]* | *' ') echo "Use English letters, digits and single spaces." >&2 && exit 1 ;;
esac
id=$(printf %s "$name" | tr 'A-Z ' 'a-z-')
word=$(printf %s "$id" | tr - _)

cd "$(dirname "$0")/.."
for file in Cargo.toml Dockerfile open-home.json README.md AGENTS.md src/*.rs tests/*.rs web/index.html .github/workflows/release.yml; do
    sed -e "s/Open Lamps/$name/g" -e "s/open-lamps/$id/g" -e "s/open_lamps/$word/g" "$file" > "$file.new"
    cat "$file.new" > "$file"
    rm "$file.new"
done
echo "The plugin is called $name now, and its id is $id. Run: cargo test"
