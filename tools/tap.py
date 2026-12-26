#!/usr/bin/env python3
"""One tap of the top left button = one experiment. (needs root; WRITES to the pad, does not put the original keys back)
Even a silent button reports its release (all zeros), so every tap shows what the messages before it did to key 1."""
import fcntl, glob, os, select, sys, time

# Single messages only: one sent within 50 ms of another wipes the key or is lost, and a long row of them silences the pad
# until it is plugged in again. GOOD is sent on by the key as it is; the others differ from it in one respect.
GOOD = [1, 3, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47]
def but(**k): return [k.get("b%d" % i, v) for i, v in enumerate(GOOD)]
M = [GOOD, *(GOOD[:n] for n in (7, 6, 5, 4, 3)), GOOD, *(but(**{f"b{i}": 0}) for i in range(1, 8)), GOOD]
M += [but(b2=v) for v in range(1, 25)] + [GOOD]
M += [but(b1=v) for v in (1, 2, 0x10, 0x12, 0x80, 0xff)]
M += [[1, 0, 0x49], [1, 0, 0xff, 0x49], [1, 2, 0xcd], [1, 2, 0xb6], [1, 3, 1], [1, 1, 1, 1, 0, 0x68], [1, 1, 1, 1, 0, 0x68], GOOD]
T = [(.02, [m]) for m in M]

t0 = time.time(); end = t0 + 1500
def say(*a): print(f"{time.time() - t0:6.1f}", *a, flush=True)
fds, held, out = {}, [], None
def number():
    for d in glob.glob("/sys/bus/usb/devices/*/idVendor"):
        d = os.path.dirname(d)
        try:
            if open(d + "/idVendor").read() + open(d + "/idProduct").read() == "1189\n8890\n": return open(d + "/devnum").read()
        except OSError: pass
def connect():
    global out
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
def replug(old):
    """waits until it has been plugged in again"""
    for fd in [*fds, *held]:
        try: os.close(fd)
        except OSError: pass
    fds.clear(); held.clear()
    while number() in (None, old):
        if time.time() > end: sys.exit("out of time")
        time.sleep(.2)
    time.sleep(1.5); connect()
    if len(fds) != 4: sys.exit("pad not found")
    say("READY")
class Gone(Exception): pass
NAMES = {"0": "keys", "1": "ANSWER", "2": "mouse", "3": "media"}
def reports(wait):
    for fd in select.select(list(fds), [], [], wait)[0]:
        try: yield NAMES[fds[fd]], os.read(fd, 64)
        except OSError: raise Gone
def tap(patience=0):
    """what one press sent: everything up to 80 ms of quiet after the release"""
    got, released, since = [], False, time.time()
    while time.time() < end:
        if patience and time.time() - since > patience: return None
        some = list(reports(.08 if released else 1))
        if released and not some: return ", ".join(got) or "silent"
        for name, b in some:
            if any(b): got.append(name + " " + b.hex(" "))
            else: released = True
    sys.exit("out of time")

dev = number(); connect()
if len(fds) != 4: sys.exit("pad not found")
say("READY", len(T), "experiments")
say("before:", tap())
for i, (gap, ms) in enumerate(T, 1):
    early = False
    try:
        for m in ms:
            os.write(out, b"\0" + bytes(m).ljust(8, b"\0")); time.sleep(gap)
        early = any(True for _ in reports(0))   # touched while the messages were still going out
        got = tap(12)
    except (Gone, OSError): got = None
    say(f"{i:3} gap {gap}", " | ".join(bytes(m).ljust(8, b"\0").hex(" ") for m in ms), "(touched early)" if early else "", "=>", got)
    if got is None:                         # frozen, or nobody tapped
        say("STUCK"); replug(dev); dev = number(); say("before:", tap())
say("DONE")
