# Macropad custom firmware

The pad now runs our own firmware (`pad/`) instead of the maker's. It is a **USB
CDC (virtual serial) device** — *not* a keyboard — so its presses reach only
Auxrs and leak to nothing else, on **Windows, macOS and Linux** alike. (The stock
firmware sent ordinary keycodes, which Auxrs couldn't read on Windows and which
leaked to the whole OS.)

Auxrs reads it in `auxrs/crates/auxrs-ipod/src/pad.rs`.

## Event protocol

One byte per event over the serial port:

- low 7 bits = control id, **bit 7 set = release**
- ids: `1` top-left · `2` top-right · `3` bottom-left · `4` bottom-right ·
  `5` knob-press · `6` knob-left (CCW) · `7` knob-right (CW)
- a knob detent is one press+release pair.

Pinout is in [PINOUT.md](PINOUT.md). The USB id is `1209:c550` ("Generic
CH55xduino").

## Flashing (easy path)

One-time toolchain, no sudo:

```sh
# flasher
cargo install wchisp
# compiler
curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | BINDIR=~/.local/bin sh
URL=https://raw.githubusercontent.com/DeqingSun/ch55xduino/ch55xduino/package_ch55xduino_mcs51_index.json
arduino-cli core update-index --additional-urls "$URL"
arduino-cli core install CH55xDuino:mcs51 --additional-urls "$URL"
```

Then, from the repo root:

```sh
./firmware/flash.sh pad      # or: ./firmware/flash.sh scanner
```

It compiles, then waits for the bootloader and flashes. When it says "plug in
now": **bridge the two pads beside the chip, plug in, release within a second.**
After it finishes, unplug and replug normally — the pad runs the new firmware and
shows up as a serial device (`/dev/ttyACM0`, or a COM port on Windows).

### Getting into the bootloader — what actually matters

These tripped us up; get them right and it's a one-shot:

- **Use a known-good DATA cable.** A power-only/flaky cable gives endless
  `unable to enumerate` errors.
- **Plug as directly into the computer as possible.** Through a hub or dock the
  bootloader often won't enumerate (`low-speed` / `not responding`), even though
  the normal firmware does.
- **Release the short within ~1 second** of plugging in. Held longer, it blocks
  enumeration entirely.
- **To try next:** the download pin is P1.5, which is also the **bottom-left
  key** — so *holding bottom-left while plugging in* may enter the bootloader with
  no pad-bridging at all. Untested; if it works, that's the easy reflash forever.

## Re-discovering the pinout

If you ever need the pinout again (different board, etc.), flash `scanner/`
instead — it prints which pin changes as you press keys / turn the knob. See the
top of `scanner/scanner.ino`.

## Notes / history

- Reflashing is **one-way**: the maker's firmware can't be read back (the WCH ISP
  bootloader has no code-flash read), so the stock binary is gone. The stock key
  *mapping* is in `../backup/README.md`; the chip's config/UID at flash time is in
  `../backup/chipinfo-2026-12-30.txt`.
- `CODE_PROTECT` was off on this unit; `DOWNLOAD_CFG` = P1.5.
