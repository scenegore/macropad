#!/usr/bin/env python3
"""What does each byte of a setup message do? (needs root; WRITES to the pad, does not put the original keys back)
Every message carries bytes that occur nowhere else, so whatever a key sends afterwards shows where it came from.
A knob click (Mute) ends a round and sends the next message; so do 12 seconds without any report."""
import fcntl, glob, os, select, sys, time

def tags(n, first=1):                       # 7 bytes that tell which number they were sent with
    return [n, *range(first + 7 * n, first + 7 * n + 7)]
def small(n): return [n, 1, 2, 3, 0, 5, 6, 7]
# one round each: the messages sent before the seven presses
STEPS = [[tags(n) for n in (14, 15, 16)],
         [[n, 0, 0, 0x67 + n] for n in (1, 2, 3, 4)],
         [tags(n) for n in (5, 6, 7, 8)],
         [tags(n) for n in (9, 10, 11, 12)],
         [[n, 1, 1, 1, 0, 0x67 + n] for n in (1, 2, 3, 4)],
         [small(n) for n in (13, 14, 15, 16)],
         [tags(n) for n in (17, 18)]]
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
        say(f"round {step + 1}", "" if clicked else "(after silence)")
        for m in STEPS[step]:
            m = bytes(m).ljust(8, b"\0")
            os.write(out, b"\0" + m); time.sleep(.05)
            say("  sent", m.hex(" "))
        step += 1; last = time.time()
say("done after round", step)
