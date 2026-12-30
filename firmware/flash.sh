#!/usr/bin/env bash
# Build and flash a sketch onto the CH552G macropad.
#
#   ./firmware/flash.sh [pad|scanner]      (default: pad)
#
# Put the pad in the BOOTLOADER first: bridge the two pads beside the chip while
# plugging in the USB cable, then release. Use a known-good DATA cable, plugged
# as directly into the computer as possible (a hub/dock often stops the
# bootloader from enumerating).
#
# Needs: arduino-cli + the CH55xDuino core, and wchisp. See README.md for setup.
set -euo pipefail

here="$(cd "$(dirname "$0")" && echo "$PWD")"
sketch="${1:-pad}"
dir="$here/$sketch"
[ -d "$dir" ] || { echo "no sketch at $dir"; exit 1; }

export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
URL="https://raw.githubusercontent.com/DeqingSun/ch55xduino/ch55xduino/package_ch55xduino_mcs51_index.json"
out="$here/out-$sketch"

echo ">> compiling $sketch ..."
arduino-cli compile -b CH55xDuino:mcs51:ch552 --additional-urls "$URL" --output-dir "$out" "$dir"

hex="$out/$sketch.ino.hex"
[ -f "$hex" ] || { echo "no hex produced at $hex"; exit 1; }

echo ">> waiting for the bootloader (4348:55e0) ... bridge the pads and plug in now"
for _ in $(seq 1 30); do
  if lsusb 2>/dev/null | grep -qiE '4348:55e0'; then
    echo ">> flashing $hex"
    exec sudo wchisp flash "$hex"
  fi
  sleep 1
done
echo "!! never saw the bootloader. Is it bridged + plugged into a direct port with a data cable?"
exit 1
