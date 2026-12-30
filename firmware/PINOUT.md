# CH552G macropad pinout

Discovered 2026-12-30 with `firmware/scanner` (chip UID 43-DE-A3-4C).

| Signal            | CH552 pin | ch55xduino # | event id |
|-------------------|-----------|--------------|----------|
| Top-left key      | P3.4      | 34           | 1        |
| Top-right key     | P3.0      | 30           | 2        |
| Bottom-left key   | P1.5      | 15           | 3        |
| Bottom-right key  | P1.1      | 11           | 4        |
| Knob press        | P3.3      | 33           | 5        |
| Encoder phase A   | P3.2      | 32           | (6/7)    |
| Encoder phase B   | P1.4      | 14           | (6/7)    |

Encoder: at rest both A,B are HIGH. Turning **CW**, A (P3.2) falls before B (P1.4)
-> id 7 (right). **CCW**, B falls first -> id 6 (left). One step per detent.

Default iPod mapping (in Auxrs `pad.rs` / conf): TL=Previous, TR=Next, BL=Menu,
BR=Play/Pause, knob press=Centre, knob left/right=scroll.

All active-LOW with internal pull-ups (switch to GND).

Notes:
- `DOWNLOAD_CFG` = **P1.5** (same pin as one key). The bootloader download pin is
  P1.5, so holding that key during plug-in may enter the ISP bootloader — to be
  tested; would remove the need to bridge pads for future reflashes.
- `CODE_PROTECT` was off; stock code flash could not be read back (one-way reflash).
- Physical key positions (top-left / top-right / bottom-left / bottom-right) still
  to be confirmed — see below once identified.
