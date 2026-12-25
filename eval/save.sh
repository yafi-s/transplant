#!/usr/bin/env bash
# save.sh RUN    keep a run's raw records in eval/records/RUN
set -e; cd "$(dirname "$0")/.."; R=eval/records/$1; T=$(mktemp -d); gh run download "$1" -p 'res-*' -D "$T"; mkdir -p "$R"; cat "$T"/*/capture.jsonl | sort -u > "$R/capture.jsonl"; rm "$T"/*/capture.jsonl; cp -r "$T"/res-* "$R/"; python3 eval/table.py "$R" > "$R/table.md" 2>/dev/null || python eval/table.py "$R" > "$R/table.md"; du -sh "$R"
