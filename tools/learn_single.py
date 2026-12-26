#!/usr/bin/env python3
"""Which message number sets what? (needs root; WRITES to the pad, does not put the original keys back)
One message a round: learn_numbers.py sent several at once, and it was unclear which of them the pad had taken.
A knob click (Mute) ends a round; so do 6 seconds of quiet, but only after something was pressed in that round.
Releases (all zeros) are written down too: they show which interface a key speaks on even if it holds nothing."""
import fcntl, glob, os, select, sys, time

def bits(n):                                # single bits, a different first one for each number
    return [n, *(1 << (n + j) % 8 for j in range(7))]
F13 = [1, 0, 0, 0x68]
STEPS = [F13, *(bits(n) for n in (13, 14, 15, 16, 5, 6, 7, 8, 9, 10, 11, 12)), F13]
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
        m = bytes(STEPS[step]).ljust(8, b"\0"); step += 1; last = None
        os.write(out, b"\0" + m)
        say(f"round {step}, sent", m.hex(" "), "" if clicked else "(after quiet)")
say("done after round", step)
