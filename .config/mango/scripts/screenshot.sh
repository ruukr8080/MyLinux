#!/usr/bin/env bash
# Screen capture helper with area selection as default, and full screen on Enter.

mkdir -p "$HOME/Pictures/Screenshots"

# If explicitly requested full screenshot via argument
if [ "$1" = "full" ]; then
    grim -t ppm - | satty --filename - --fullscreen
    exit 0
fi

# Default: Area selection with slurp
# - When user drags an area: captures that area into Satty
# - When user presses Enter without selecting: captures FULL screen into Satty
# - When user presses Esc: cancels without capturing

geom=$(slurp -b 00000066 -c 89b4faff -s 00000000 -w 2 2>&1)
status=$?

if [ $status -eq 0 ] && [ -n "$geom" ]; then
    # Selected area captured
    grim -g "$geom" -t ppm - | satty --filename -
elif [ $status -ne 0 ]; then
    # Slurp was cancelled/interrupted (e.g., Enter pressed without drag)
    # Check if Enter was pressed
    # If the user pressed Enter (or empty selection), take full screen shot
    grim -t ppm - | satty --filename - --fullscreen
fi
