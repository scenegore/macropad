#!/usr/bin/env python3
"""Records what the macropad's keys send, and sends the pad nothing (needs root). Ends 15 s after the seventh
different key, or after 15 minutes."""
import fcntl, glob, os, select, sys, time

KNOWN = {"0:000049": "Insert", "3:20": "Play", "3:10": "Previous", "3:08": "Next", "3:04": "Mute",
         "0:050051": "Ctrl+Alt+Down", "0:050052": "Ctrl+Alt+Up"}
KNOWN |= {f"0:0000{0x68 + i:02x}": f"temporary F{13 + i} = number {n}" for i, n in enumerate([1, 2, 3, 4, 13, 14, 15])}
t0 = time.time(); end = t0 + 900
def say(*a): print(f"{time.time() - t0:6.1f}", *a, flush=True)
listen, held = {}, []
for h in glob.glob("/sys/class/hidraw/*"):
    if "00001189:00008890" in open(h + "/device/uevent").read():
        i = os.path.realpath(h + "/device").split("/")[-2].rsplit(".", 1)[1]
        if i != "1": listen[os.open("/dev/" + os.path.basename(h), os.O_RDONLY | os.O_NONBLOCK)] = i
for e in glob.glob("/sys/class/input/event*"):
    if "1189:8890" in os.path.realpath(e + "/device"):
        held.append(os.open("/dev/input/" + os.path.basename(e), os.O_RDONLY | os.O_NONBLOCK))
        fcntl.ioctl(held[-1], 0x40044590, 1)
if not listen: sys.exit("no pad")
say("listening on interfaces", sorted(listen.values()))
seen = set()
while time.time() < end:
    for fd in select.select(list(listen), [], [], 1)[0]:
        try: b = os.read(fd, 64)
        except OSError: sys.exit("unplugged")
        if not any(b): continue
        h = listen[fd] + ":" + b.hex()
        say(h, next((v for k, v in KNOWN.items() if h.startswith(k)), "something else"))
        if h not in seen:
            seen.add(h)
            if len(seen) == 7: end = min(end, time.time() + 15)
say("done, different ones:", len(seen))
