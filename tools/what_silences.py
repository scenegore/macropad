#!/usr/bin/env python3
"""Which message makes the macropad go quiet? (needs root; may WRITE to key number 1)
1. Waits for replugging and records seven keys, sending nothing. Stops there unless all seven are the originals.
2. While the knob is being turned, sends one small message at a time and watches whether the knob still reports."""
import fcntl, glob, os, select, sys, time

KNOWN = {"0:000049": "Insert", "3:20": "Play", "3:10": "Previous", "3:08": "Next", "3:04": "Mute",
         "0:050051": "Ctrl+Alt+Down", "0:050052": "Ctrl+Alt+Up"}
TEMP = {f"0:0000{0x68 + i:02x}": f"temporary F{13 + i} = number {n}" for i, n in enumerate([1, 2, 3, 4, 13, 14, 15])}
STEPS = [("8 zero bytes", 8, []), ("key 1, empty entry, 8 bytes", 8, [1, 1, 1, 0, 0, 0]),
         ("key 1 = F13, 8 bytes", 8, [1, 1, 1, 1, 0, 0x68]), ("save, 8 bytes", 8, [0xaa, 0xaa]), ("64 zero bytes", 64, [])]
t0 = time.time()
def say(*a): print(f"{time.time() - t0:6.1f}", *a, flush=True)
def pad():
    for d in glob.glob("/sys/bus/usb/devices/*/idVendor"):
        d = os.path.dirname(d)
        try:
            if open(d + "/idVendor").read() + open(d + "/idProduct").read() == "1189\n8890\n":
                return d, int(open(d + "/busnum").read()), int(open(d + "/devnum").read())
        except OSError: pass

before = pad(); say("ready to be plugged in again; now", before)
while time.time() - t0 < 1500 and ((now := pad()) is None or now == before): time.sleep(.2)
if pad() in (None, before): sys.exit("not plugged in again")
time.sleep(1.5)
listen, held, out = {}, [], None
for h in glob.glob("/sys/class/hidraw/*"):
    if "00001189:00008890" in open(h + "/device/uevent").read():
        i = os.path.realpath(h + "/device").split("/")[-2].rsplit(".", 1)[1]
        fd = os.open("/dev/" + os.path.basename(h), (os.O_RDWR if i == "1" else os.O_RDONLY) | os.O_NONBLOCK)
        listen[fd] = i
        if i == "1": out = fd
for e in glob.glob("/sys/class/input/event*"):
    if "1189:8890" in os.path.realpath(e + "/device"):
        held.append(os.open("/dev/input/" + os.path.basename(e), os.O_RDONLY | os.O_NONBLOCK))
        fcntl.ioctl(held[-1], 0x40044590, 1)
say("found; interfaces", sorted(listen.values()))

def reports(seconds):
    """presses during that time, as (what, name); everything from interface 1 is written down too"""
    until = time.time() + seconds
    while (left := until - time.time()) > 0:
        for fd in select.select(list(listen), [], [], left)[0]:
            try: b = os.read(fd, 64)
            except OSError as x: sys.exit(f"unplugged ({x})")
            if listen[fd] == "1": say("ANSWER from the setup interface:", b.hex())
            elif any(b):
                h = listen[fd] + ":" + b.hex()
                yield h, next((v for k, v in (KNOWN | TEMP).items() if h.startswith(k)), "something else")
def alive(seconds): return next(reports(seconds), None) is not None

say("PART 1, nothing sent")
seen, quiet = {}, time.time() + 90
while len(seen) < 7 and time.time() < quiet:
    for h, name in reports(1): say(h, name); seen[h] = name; quiet = time.time() + 40
same = set(seen.values()) == set(KNOWN.values())
say("all seven originals" if same else f"NOT all the originals: {sorted(seen.values())}")
if not same: sys.exit()

say("PART 2")
for name, size, b in STEPS:
    if not alive(60): sys.exit("knob not being turned; stopped before: " + name)
    n = os.write(out, b"\0" + bytes(b).ljust(size, b"\0"))
    say("sent", name, "->", n)
    list(reports(.5))                       # let what was already under way arrive
    if alive(6): say("  still reports"); continue
    say("  SILENT after", name)
    d, bus, dev = pad()
    with open(f"/dev/bus/usb/{bus:03}/{dev:03}", "wb") as f:
        try: fcntl.ioctl(f, 0x5514, 0); say("  USB reset done")
        except OSError as x: say("  USB reset failed", x)
    say("  after the reset:", "reports again" if alive(15) else "still silent")
    break
else: say("nothing silenced it; key number 1 should now be F13")
say("done")
