// Pin scanner for the CH552G macropad (4 keys + EC11 knob).
//
// The stock firmware is closed, so we do not know which chip pins the keys,
// the encoder's two phases and the encoder's push are wired to. This sketch
// turns every bonded GPIO into an input with a pull-up and reports, over USB
// serial, whenever one changes. Flash it, open the serial port, then:
//
//   1. Press each of the four keys in turn  -> one pin goes LOW then HIGH.
//   2. Press the knob                        -> one pin goes LOW then HIGH.
//   3. Turn the knob slowly, a click at a time, one way then the other
//      -> TWO pins toggle in a repeating quadrature pattern (A and B).
//
// Note which pin is which and send it back; that is the whole pinout.
//
// This is a ch55xduino sketch (plain C / SDCC, USBSerial_* API). Board: CH552,
// 16 MHz internal clock, default CDC USB.

// Every GPIO bonded out on the CH552G SOP-16 EXCEPT P3.6/P3.7 (the USB D-/D+
// lines) and any dedicated download pad. ch55xduino numbers pins as
// port*10 + bit, so P1.4 is 14 (printed below as "P1.4") and P3.0 is 30.
#define N 11
__code const uint8_t PINS[N] = { 10, 11, 14, 15, 16, 17, 30, 31, 32, 33, 34 };

uint8_t last[N];

// Print a pin number like 32 as "P3.2" (port = num/10, bit = num%10).
void printPin(uint8_t num) {
  USBSerial_print("P");
  USBSerial_print(num / 10);
  USBSerial_print(".");
  USBSerial_print(num % 10);
}

void setup() {
  uint8_t i;
  for (i = 0; i < N; i++) {
    pinMode(PINS[i], INPUT_PULLUP);
  }
  // Let the pull-ups settle, then take the resting state as the baseline.
  delay(50);
  for (i = 0; i < N; i++) {
    last[i] = digitalRead(PINS[i]);
  }

  USBSerial_println("scanner ready. press keys / turn knob.");
  USBSerial_print("resting: ");
  for (i = 0; i < N; i++) {
    printPin(PINS[i]);
    USBSerial_print(last[i] ? "=1 " : "=0 ");
  }
  USBSerial_println("");
}

void loop() {
  uint8_t i, now;
  for (i = 0; i < N; i++) {
    now = digitalRead(PINS[i]);
    if (now != last[i]) {
      last[i] = now;
      printPin(PINS[i]);
      USBSerial_println(now ? " -> HIGH (released)" : " -> LOW  (pressed)");
    }
  }
  delay(2);  // ~2 ms poll: fast enough for a hand-turned knob, cheap debounce
}
