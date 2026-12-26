#!/usr/bin/env python3
"""Puts the four buttons back to what they were when the pad came (needs root). Waits for the pad if it is not there.
One setting = two messages right after each other: [button 1-4, 7 bytes], [type]. Type 0: the bytes are a keyboard
report; 1: modifiers, then a mouse report; 2: a media report. Alone, the first would get the type sent last."""
import glob, os, sys, time
KEYS = {1: ("Previous", 2, [0x10]), 2: ("Next", 2, [0x08]), 3: ("Insert", 0, [0, 0, 0x49]), 4: ("Play/pause", 2, [0x20])}
def setup():
    for h in glob.glob("/sys/class/hidraw/*"):
        try:
            if "00001189:00008890" in open(h + "/device/uevent").read() and \
               os.path.realpath(h + "/device").split("/")[-2].endswith(".1"): return "/dev/" + os.path.basename(h)
        except OSError: pass
end = time.time() + 1200
while not (path := setup()):
    if time.time() > end: sys.exit("pad not found")
    time.sleep(.3)
time.sleep(1.5)
out = os.open(path, os.O_RDWR)
def send(b): os.write(out, b"\0" + bytes(b).ljust(8, b"\0"))
for n, (name, kind, data) in KEYS.items():
    send([n, *data]); time.sleep(.02); send([kind]); time.sleep(.6)
    print("sent", n, name, flush=True)
print("DONE")
