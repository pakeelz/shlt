#!/usr/bin/env bash
set -euo pipefail

shlt_message="$(shlt -n --no-notify)"
if [[ "$shlt_message" =~ "in" ]]; then
  next_pray="$(shlt -n --no-notify)"
  notify-send -i "$HOME/.local/share/shlt/shlt.png" -a "Shlt" "Shlt" "$next_pray"
fi
