#!/usr/bin/env python3
"""What does each byte of a setup message do? (needs root; WRITES to the pad, does not put the original keys back)
Every message carries bytes that occur nowhere else, so whatever a key sends afterwards shows where it came from.
A knob click (Mute) ends a round and sends the next message; so do 12 seconds without any report."""
import fcntl, glob, os, select, sys, time

def tags(s, first): return [0x10 + 8 * s + j for j in range(first, 8)]
STEPS = [[1, *tags(0, 1)], [2, *tags(1, 1)], [3, *tags(2, 1)], [4, *tags(3, 1)], [0xaa, 0xaa],
         [1, 1, *tags(4, 2)], [1, 2, *tags(5, 2)], [1, 3, *tags(6, 2)], [13, *tags(7, 1)]]
t0 = time.time(); end = t0 + 1500
def say(*a): print(f"{time.time() - t0:6.1f}", *a, flush=True)
fds, held, out = {}, [], None
for h in glob.glob("/sys/class/hidraw/*"):
    if "00001189:00008890" in open(h + "/device/uevent").read():
        i = os.path.realpath(h + "/device").split("/")[-2].rsplit(".", 1)[1]
        fd = os.open("/dev/" + os.path.basename(h), (os.O_RDWR if i == "1" else os.O_RDONLY) | os.O_NONBLOCK)
        fds[fd] = i
        if i == "1": out = fd
for e in glob.glob("/sys/class/input/event*"):
    if "1189:8890" in os.path.realpath(e + "/device"):
        held.append(os.open("/dev/input/" + os.path.basename(e), os.O_RDONLY | os.O_NONBLOCK))
        fcntl.ioctl(held[-1], 0x40044590, 1)
if len(fds) != 4: sys.exit("pad not found")
say("ready; round 0, nothing sent")
NAMES = {"0": "keys", "1": "ANSWER", "2": "mouse", "3": "media"}
step, last = 0, None                        # last: when something was last reported; None until the first press
while time.time() < end:
    clicked = False
    for fd in select.select(list(fds), [], [], .5)[0]:
        try: b = os.read(fd, 64)
        except OSError: sys.exit("unplugged")
        last = time.time()
        if any(b):
            say(" ", NAMES[fds[fd]], b.hex(" "))
            clicked |= fds[fd] == "3" and b[0] == 4
    if clicked or (last and time.time() - last > 12):
        if step == len(STEPS): break
        time.sleep(.4)                      # let the click's release arrive first
        m = bytes(STEPS[step]).ljust(8, b"\0"); step += 1
        os.write(out, b"\0" + m); last = time.time()
        say(f"round {step}, sent", m.hex(" "), "" if clicked else "(after silence)")
say("done after round", step)
