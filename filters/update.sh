#!/usr/bin/env bash

set -e

mkdir -p filters

URL="https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts"
TEMP_FILE="filters/default.txt.tmp"

echo "Downloading updated domain filter list..."

if ! curl -fLsS "$URL" -o "$TEMP_FILE"; then
    echo "Download failed. Existing filters were preserved."
    rm -f "$TEMP_FILE"
    exit 1
fi

if [ ! -s "$TEMP_FILE" ]; then
    echo "Downloaded filter file is empty."
    rm -f "$TEMP_FILE"
    exit 1
fi

mv "$TEMP_FILE" filters/default.txt

echo "Filter list updated successfully."
echo "File: filters/default.txt"
