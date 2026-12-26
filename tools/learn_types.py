#!/usr/bin/env python3
"""What makes a key a media key or a mouse button? (needs root; WRITES to the pad, does not put the original keys back)
Repeats, spaced out, the messages after which media 01 and mouse 01 were seen, then tries values for the third byte.
A knob click (Mute) ends a round; so do 6 seconds of quiet, but only after something was pressed in that round."""
import fcntl, glob, os, select, sys, time

SEEN = [1, 2, 3, 0, 5, 6, 7]                 # with 13-16 in front, one of these made key 1 send media 01
def third(first, *rest): return [[k, 2, first + k - 1, *rest] for k in (1, 2, 3, 4)]
STEPS = [[[13, *SEEN]], [[14, *SEEN]], [[15, *SEEN]], [[16, *SEEN]],
         [[k, 1, 1] for k in (1, 2, 3, 4)],                         # find_keys.py, first half
         [[k, 1, 1, 1, 0, 0x67 + k] for k in (1, 2, 3, 4)],         # and second half
         third(1), third(5),
         third(1, 0x10, 0x20, 4, 8, 0x40), third(5, 0x10, 0x20, 4, 8, 0x40),
         [[12 + k, k, 2, 0x10, 0x20] for k in (1, 2, 3)],           # is the second byte the key there?
         [[4 + k, k, 2, 0x10, 0x20] for k in (1, 2, 3, 4)]]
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
step, last = 0, None                        # last: when something was last reported in this round
while time.time() < end:
    clicked = False
    for fd in select.select(list(fds), [], [], .5)[0]:
        try: b = os.read(fd, 64)
        except OSError: sys.exit("unplugged")
        if any(b): last = time.time()
        say(" ", NAMES[fds[fd]], b.hex(" ") if any(b) else "-")
        clicked |= fds[fd] == "3" and b[0] == 4
    if clicked or (last and time.time() - last > 6):
        if step == len(STEPS): break
        time.sleep(.3)                      # let the click's release arrive first
        say(f"round {step + 1}", "" if clicked else "(after quiet)")
        for m in STEPS[step]:
            m = bytes(m).ljust(8, b"\0")
            os.write(out, b"\0" + m); say("  sent", m.hex(" ")); time.sleep(.5)
        step += 1; last = None
say("done after round", step)
