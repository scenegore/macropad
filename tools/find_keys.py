#!/usr/bin/env python3
"""Which number inside the macropad is which key? (needs root; WRITES to the pad)
Gives the numbers 1-4 and 13-15 the keys F13-F19, 8 bytes a message, then records what the keys send, also after the
pad has been plugged in again. It does not put the original keys back."""
import fcntl, glob, os, select, sys, time

NUMBERS = [1, 2, 3, 4, 13, 14, 15]
KNOWN = {"0:000049": "Insert", "3:20": "Play", "3:10": "Previous", "3:08": "Next", "3:04": "Mute",
         "0:050051": "Ctrl+Alt+Down", "0:050052": "Ctrl+Alt+Up"}
KNOWN |= {f"0:0000{0x68 + i:02x}": f"F{13 + i} = NUMBER {n}" for i, n in enumerate(NUMBERS)}
t0 = time.time(); end = t0 + 1500
def say(*a): print(f"{time.time() - t0:6.1f}", *a, flush=True)
def connect():
    fds, held = {}, []
    for h in glob.glob("/sys/class/hidraw/*"):
        if "00001189:00008890" in open(h + "/device/uevent").read():
            i = os.path.realpath(h + "/device").split("/")[-2].rsplit(".", 1)[1]
            fds[os.open("/dev/" + os.path.basename(h), (os.O_RDWR if i == "1" else os.O_RDONLY) | os.O_NONBLOCK)] = i
    for e in glob.glob("/sys/class/input/event*"):
        if "1189:8890" in os.path.realpath(e + "/device"):
            held.append(os.open("/dev/input/" + os.path.basename(e), os.O_RDONLY | os.O_NONBLOCK))
            fcntl.ioctl(held[-1], 0x40044590, 1)
    return fds, held

fds, held = connect()
if len(fds) != 4: sys.exit("pad not found")
out = next(fd for fd, i in fds.items() if i == "1")
def send(*b): os.write(out, b"\0" + bytes(b).ljust(8, b"\0")); time.sleep(.05)
send(0)
for i, n in enumerate(NUMBERS):
    send(n, 1, 1, 0, 0, 0); send(n, 1, 1, 1, 0, 0x68 + i); send(0xaa, 0xaa); time.sleep(.2)
say("temporary keys sent; ROUND 1, before replugging")
again, seen = False, set()
while time.time() < end:
    try:
        for fd in select.select(list(fds), [], [], .5)[0]:
            b = os.read(fd, 64)
            if not any(b): continue
            h = fds[fd] + ":" + b.hex()
            say(h, next((v for k, v in KNOWN.items() if h.startswith(k)), "something else"))
            if again:
                seen.add(h)
                if len(seen) == 7: end = min(end, time.time() + 8)
    except OSError:
        for fd in [*fds, *held]:
            try: os.close(fd)
            except OSError: pass
        say("unplugged"); fds = {}
        while len(fds) < 4 and time.time() < end:
            time.sleep(1.5)
            try: fds, held = connect()
            except OSError: fds = {}
        again = True; say("ROUND 2, after replugging")
say("done")
