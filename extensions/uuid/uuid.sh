#!/bin/sh
# "uuid" gives one new UUID, "uuid 5" five. ↩ pastes it, ⌘↩ copies it.

count=$1
case "$count" in
    ''|*[!0-9]*) count=1 ;;
esac
[ "$count" -gt 20 ] && count=20

printf '{"items": ['
i=0
while [ $i -lt "$count" ]; do
    id=$(uuidgen | tr '[:upper:]' '[:lower:]')
    [ $i -eq 0 ] || printf ','
    printf '{"title": "%s", "subtitle": "Random UUID (v4)", "icon": "🎲",' "$id"
    printf ' "action": {"type": "paste", "text": "%s", "label": "Paste UUID"},' "$id"
    printf ' "alt": {"type": "copy", "text": "%s", "label": "Copy UUID"}}' "$id"
    i=$((i + 1))
done
printf ']}\n'
