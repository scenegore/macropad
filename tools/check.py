#!/usr/bin/env python3
"""Do all seven controls send what they sent when the pad came? Only listens; the keys keep working (needs root)."""
import glob, os, select, sys, time
WANT = {"3:10": "Previous", "3:08": "Next", "0:000049": "Insert", "3:20": "Play/pause",
        "0:050051": "Knob left", "0:050052": "Knob right", "3:04": "Knob press"}
fds = {}
for h in glob.glob("/sys/class/hidraw/*"):
    if "00001189:00008890" in open(h + "/device/uevent").read():
        i = os.path.realpath(h + "/device").split("/")[-2].rsplit(".", 1)[1]
        fds[os.open("/dev/" + os.path.basename(h), os.O_RDONLY | os.O_NONBLOCK)] = i
if len(fds) != 4: sys.exit("pad not found")
print("READY", flush=True)
seen, t0, last = set(), time.time(), None
while len(seen) < 7 and time.time() - t0 < 1200 and not (last and time.time() - last > 15):
    for fd in select.select(list(fds), [], [], .5)[0]:
        try: b = os.read(fd, 64)
        except OSError: sys.exit("unplugged")
        if not any(b): continue
        last = time.time()
        name = next((n for k, n in WANT.items() if (fds[fd] + ":" + b.hex()).startswith(k) and not any(b[len(k) // 2 - 1:])), None)
        print(f"{last - t0:6.1f}", fds[fd], b.hex(" "), name or "UNEXPECTED", flush=True)
        if name: seen.add(name)
missing = [n for n in WANT.values() if n not in seen]
print("RESULT", "all seven work" if not missing else "not seen: " + ", ".join(missing))
