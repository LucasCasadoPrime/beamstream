#!/bin/sh
# "time" lists every city, "time tok" only Tokyo. ↩ copies the time, ⌘↩ the city and the time.

query=$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')

# Flag, city, time zone.
cities="🇫🇷|Paris|Europe/Paris
🇬🇧|London|Europe/London
🇺🇸|New York|America/New_York
🇺🇸|San Francisco|America/Los_Angeles
🇨🇦|Montréal|America/Toronto
🇧🇷|São Paulo|America/Sao_Paulo
🇦🇪|Dubai|Asia/Dubai
🇮🇳|Mumbai|Asia/Kolkata
🇸🇬|Singapore|Asia/Singapore
🇯🇵|Tokyo|Asia/Tokyo
🇦🇺|Sydney|Australia/Sydney"

printf '{"items": ['
first=1
printf '%s\n' "$cities" | while IFS='|' read -r flag city zone; do
    lower=$(printf '%s' "$city" | tr '[:upper:]' '[:lower:]')
    case "$lower" in
        *"$query"*) ;;
        *) continue ;;
    esac
    time=$(TZ=$zone date +%H:%M)
    day=$(TZ=$zone date '+%a %d %b')
    [ $first -eq 1 ] || printf ','
    first=0
    printf '{"title": "%s", "subtitle": "%s", "accessory": "%s", "icon": "%s",' "$city" "$time" "$day" "$flag"
    printf ' "action": {"type": "copy", "text": "%s", "label": "Copy Time"},' "$time"
    printf ' "alt": {"type": "copy", "text": "%s %s", "label": "Copy City and Time"}}' "$city" "$time"
done
printf ']}\n'
