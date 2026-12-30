# Macropad

Everything for one particular cheap macropad — **four keys (2x2) and one knob, no
lights, USB `1189:8890`, product "CH552", serial "key041", CH552G chip** — used as
the click wheel for [Auxrs](../Auxrs)'s iPod player.

There are two parts:

- **`firmware/`** — **custom firmware (current).** Replaces the maker's firmware so
  the pad is a USB serial device Auxrs reads on **Windows, macOS and Linux**.
- **`app/`** — the original tool (legacy). It reconfigured the keys stored in the
  *stock* firmware; it is only useful on an un-reflashed pad. See
  [The app](#the-app-legacy) below.

Many pads share the USB number `1189:8890` but differ inside; this is all specific
to this unit (`lsusb -v -d 1189:8890` shows the serial).

## Custom firmware (current)

The pad now runs [`firmware/pad`](firmware/pad): a **USB CDC (virtual serial)**
device — not a keyboard — so its presses reach only Auxrs and leak to nothing
else. It sends one byte per event (control id + press/release bit); details and
the pinout are in [`firmware/README.md`](firmware/README.md) and
[`firmware/PINOUT.md`](firmware/PINOUT.md).

Build and flash (after the one-time toolchain setup in `firmware/README.md`):

    ./firmware/flash.sh pad

Bridge the two pads beside the chip, plug in (**good data cable, straight into the
computer, release within a second**), and it flashes. Then replug normally.

> **Reflashing is one-way.** The maker's firmware can't be read back (the WCH ISP
> bootloader has no code-flash read), so the stock binary is gone for good. The
> stock key mapping is preserved in [`backup/README.md`](backup/README.md) and the
> chip's config/UID at flash time in `backup/chipinfo-2026-12-30.txt`.

## The app (legacy)

Before reflashing, the pad kept the maker's firmware and this app changed the keys
*stored in the pad*, so they worked on every computer without the app running.
It's superseded by the custom firmware but kept for reference / for a stock pad.

![The app](docs/app.png)

- Each of the four buttons: a key with modifiers, a media key, a mouse button or scrolling
- **Rotate** is for a pad that stands with the knob on top: every key keeps its place as you see it
- The knob stays as it came; no way to change it over USB is known
- The pad cannot say what is stored in it, so the app keeps its own note; `backup/` has the keys it came with

Build it, with [Rust](https://rustup.rs):

    cd app
    cargo build --release
    ./target/release/macropad

On Linux it asks once for permission (a udev rule). **On Windows the app only
shows the keys:** programs there always send this pad 64 bytes at once, which makes
it fall silent until it is plugged in again — one of the reasons the custom
firmware exists.

## Background: how the stock pad stored keys

(Reverse-engineering notes, from before reflashing.) This pad does not speak the
format of [ch57x-keyboard-tool](https://github.com/kriomant/ch57x-keyboard-tool)
that others with the same USB number do. Messages go to interface 1, eight bytes
each, without a report number. A setting takes two of them, 20 ms apart:

    [button 1-4, 7 bytes of content]
    [kind]          0 keyboard: the bytes are the report it will send (modifiers, 0, keys)
                    1 mouse: modifiers, then the report (buttons, x, y, wheel)
                    2 media: the report (one bit for each key)

Then wait half a second. A first message without the second gets the kind that was sent last. The first message after
plugging in can get lost. It is kept at once, without a command to save.

In the chip's settings memory (128 bytes) each control is `aa`, 7 bytes, kind: four buttons, two unused, knob left, press,
right. To read it, bridge the two bare holes beside the chip while plugging in, then `wchisp eeprom dump file`.

`tools/restore.py` puts the original buttons back, `tools/check.py` checks all seven controls. The other scripts there and
the logs in `backup/` are the way to these findings; several can silence the pad.

GPL-2.0. The font in `app/assets` is under the SIL Open Font License.
