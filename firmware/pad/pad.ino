// Custom firmware for the CH552G macropad, as the Auxrs iPod click wheel.
//
// A USB CDC (virtual serial) device -- NOT a keyboard -- so nothing leaks to
// the OS, and Auxrs reads it the same way on Windows, macOS and Linux.
//
// It sends ONE BYTE per event:
//     low 7 bits = control id,  bit 7 = 0 pressed / 1 released
//   ids: 1 top-left  2 top-right  3 bottom-left  4 bottom-right
//        5 knob-press  6 knob-left (CCW)  7 knob-right (CW)
// A knob detent sends a press+release pair for id 6 or 7.
//
// Pinout discovered 2026-12-30 (see ../PINOUT.md). ch55xduino, SDCC, plain C.
// Board: CH552, 16 MHz internal clock, default CDC USB.

#define PIN_TL    34   // P3.4
#define PIN_TR    30   // P3.0
#define PIN_BL    15   // P1.5
#define PIN_BR    11   // P1.1
#define PIN_PRESS 33   // P3.3
#define PIN_ENCA  32   // P3.2  (phase A)
#define PIN_ENCB  14   // P1.4  (phase B)

#define ID_TL    1
#define ID_TR    2
#define ID_BL    3
#define ID_BR    4
#define ID_PRESS 5
#define ID_LEFT  6
#define ID_RIGHT 7

#define NKEYS 5
__code const uint8_t KEY_PIN[NKEYS] = { PIN_TL, PIN_TR, PIN_BL, PIN_BR, PIN_PRESS };
__code const uint8_t KEY_ID[NKEYS]  = { ID_TL,  ID_TR,  ID_BL,  ID_BR,  ID_PRESS  };

#define DEBOUNCE 3           // consecutive equal reads (~3 ms at 1 ms poll)

uint8_t keyState[NKEYS];     // debounced level: 1 = up, 0 = pressed
uint8_t keyCand[NKEYS];      // raw candidate
uint8_t keyCnt[NKEYS];       // how long the candidate has held

uint8_t encRest;             // 1 while both phases are HIGH (a detent)
uint8_t encArmed;            // 1 once a direction is known this detent
uint8_t encDir;             // 1 = right (CW), 0 = left (CCW)

static void emit(uint8_t id, uint8_t pressed) {
  USBSerial_write(pressed ? id : (uint8_t)(id | 0x80));
  USBSerial_flush();
}

void setup() {
  uint8_t i;
  for (i = 0; i < NKEYS; i++) {
    pinMode(KEY_PIN[i], INPUT_PULLUP);
    keyState[i] = 1;
    keyCand[i]  = 1;
    keyCnt[i]   = 0;
  }
  pinMode(PIN_ENCA, INPUT_PULLUP);
  pinMode(PIN_ENCB, INPUT_PULLUP);
  encRest  = 1;
  encArmed = 0;
  encDir   = 0;
}

void loop() {
  uint8_t i, r, a, b;

  // Keys: emit on a debounced change (r == 0 means pressed).
  for (i = 0; i < NKEYS; i++) {
    r = digitalRead(KEY_PIN[i]);
    if (r != keyCand[i]) {
      keyCand[i] = r;
      keyCnt[i]  = 0;
    } else if (keyCnt[i] < DEBOUNCE) {
      keyCnt[i]++;
      if (keyCnt[i] == DEBOUNCE && r != keyState[i]) {
        keyState[i] = r;
        emit(KEY_ID[i], r ? 0 : 1);
      }
    }
  }

  // Encoder: the first phase to fall out of a detent sets the direction; one
  // step is emitted when both phases return HIGH (next detent).
  a = digitalRead(PIN_ENCA);
  b = digitalRead(PIN_ENCB);
  if (a && b) {
    if (!encRest && encArmed) {
      emit(encDir ? ID_RIGHT : ID_LEFT, 1);
      emit(encDir ? ID_RIGHT : ID_LEFT, 0);
      encArmed = 0;
    }
    encRest = 1;
  } else if (encRest) {
    if (!a && b) {            // A fell first -> clockwise -> right
      encDir = 1; encArmed = 1;
    } else if (a && !b) {     // B fell first -> counter-clockwise -> left
      encDir = 0; encArmed = 1;
    }                         // both low at once: ambiguous, skip this detent
    encRest = 0;
  }

  delay(1);
}
