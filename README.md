# Macropad

A small app for one particular macropad: **four keys (2x2) and one knob, no lights, USB `1189:8890`, product "CH552",
serial number "key041"**, with a CH552G chip. Many other pads have the same USB number but store their keys differently;
for those use [ch57x-keyboard-tool](https://github.com/kriomant/ch57x-keyboard-tool). On Linux, `lsusb -v -d 1189:8890`
shows the serial number.

It keeps the maker's firmware and stores the keys in the pad, so they work on every computer and the app need not stay open.

![The app](docs/app.png)

- Each of the four buttons: a key with modifiers, a media key, a mouse button or scrolling
- **Rotate** is for a pad that stands with the knob on top: every key keeps its place as you see it, so Previous and Next are
  still the two upper ones
- The knob stays as it came; no way to change it over USB is known
- A press on the pad lights up in the app
- The pad cannot say what is stored in it, so the app keeps its own note of that; `backup/` has the keys it came with

## Install

Downloads are under [Releases](https://github.com/scenegore/macropad/releases). They are not signed.

- **Windows:** `Macropad-setup.exe`; at the warning choose "More info", "Run anyway"
- **macOS:** open `Macropad-mac.dmg` and drag the app to Applications; then "Open Anyway" under Privacy & Security in the settings
- **Debian, Ubuntu:** `sudo apt install ./Macropad-linux.deb`
- **Fedora:** `sudo dnf install --no-gpgchecks ./Macropad-linux.rpm`

Or build it, with [Rust](https://rustup.rs):

    cd app
    cargo build --release
    ./target/release/macropad
    ./target/release/macropad install    # into the app menu, Linux

On Linux it asks once for permission (a udev rule). Only Linux has been tried. **On Windows the app only
shows the keys:** programs there always send this pad 64 bytes at once, which makes it fall silent until it is plugged in
again. Change the keys on Linux; they are stored in the pad and work everywhere.

## How this pad stores keys

This pad does not speak the format of
[ch57x-keyboard-tool](https://github.com/kriomant/ch57x-keyboard-tool) that others with the same USB number do.
Messages go to interface 1, eight bytes each, without a report number. A setting takes two of them, 20 ms apart:

    [button 1-4, 7 bytes of content]
    [kind]          0 keyboard: the bytes are the report it will send (modifiers, 0, keys)
                    1 mouse: modifiers, then the report (buttons, x, y, wheel)
                    2 media: the report (one bit for each key)

Then wait half a second. A first message without the second gets the kind that was sent last. The first message after
plugging in can get lost. It is kept at once, without a command to save.

In the chip's settings memory (128 bytes) each control is `aa`, 7 bytes, kind: four buttons, two unused, knob left, press,
right. To read it, bridge the two bare holes beside the chip while plugging in, then `wchisp -u eeprom dump file`.

`tools/restore.py` puts the original buttons back, `tools/check.py` checks all seven controls. The other scripts there and
the logs in `backup/` are the way to these findings; several can silence the pad.

GPL-2.0. The font in
`app/assets` is under the SIL Open Font License.
